# consumer: main.command.watch.board.contract
# publish: main.command.watch.board.tests
include("runtests.setup.jl")

@testset verbose=true "Watch board CLI" begin
    companion = get(ENV, "RECUR_WATCH_BIN", joinpath(dirname(RECUR_BIN), Sys.iswindows() ? "recur-watch.exe" : "recur-watch"))

    function invoke(root, args...; bin=companion, fault=nothing)
        cmd = `$bin board $args -d $root --json`
        fault === nothing || (cmd = addenv(cmd, "RECUR_WATCH_TEST_FAULT" => fault))
        out, err = IOBuffer(), IOBuffer()
        proc = run(pipeline(ignorestatus(cmd), stdout=out, stderr=err))
        return (; code=proc.exitcode, out=String(take!(out)), err=String(take!(err)))
    end
    function board(root, args...)
        run = invoke(root, args...)
        run.code == 0 || error("board $(join(args, ' ')) failed: $(run.err)")
        JSON3.read(run.out)
    end
    function snapshot(root)
        Dict(relpath(joinpath(dir, name), root) => read(joinpath(dir, name))
            for (dir, _, names) in walkdir(root) for name in names)
    end
    function tree(root)
        board(root, "create", "same", "--confirm")
        board(root, "add-node", "manager", "--parent", "root", "--confirm")
        board(root, "add-node", "worker", "--parent", "root.manager", "--confirm")
        board(root, "show")
    end
    function assign_args(from, to, task, n=1)
        ["assign", "--from", from, "--to", to, "--task", task, "--attempt", string(n), "--body", "Check $task"]
    end
    function reply_args(assignment, n=1; evidence="proof.txt")
        ["reply", assignment, "--attempt", string(n), "--body", "Checked", "--evidence", evidence]
    end
    review_args(id, decision, reason) = ["review", id, "--decision", decision, "--reason", reason]
    assign(root, args...) = String(board(root, assign_args(args...)..., "--confirm").trace_id)
    reply(root, args...) = String(board(root, reply_args(args...)..., "--confirm").trace_id)
    drain(root, node) = board(root, "drain", node, "--confirm")
    row(root, id) = only(r for r in board(root, "show").tasks if r.assignment == id)
    function assert_signal(batch, expected)
        signal = only(batch)
        @test collect(keys(signal)) == [:trace_ids]
        @test signal.trace_ids == [expected]
    end
    function producer(root, recipient, id)
        inbox = joinpath(root, board(root, "show").nodes[recipient].inbox)
        ok, output, err = run_recur(["trace-id", id, "-d", inbox, "--json"])
        ok || error("trace-id failed: $err")
        result = JSON3.read(output)
        @test result.coverage.complete
        joinpath(inbox, only(result.files))
    end

    @testset "Board identity and setup" begin
        mktempdir() do a
            board(a, "create", "collision", "--confirm")
            conflict = joinpath(a, "nodes", "root", "occupied", "inbox")
            mkpath(dirname(conflict))
            write(conflict, "pre-existing file")
            before = snapshot(a)
            for suffix in ([], ["--confirm"])
                @test invoke(a, "add-node", "occupied", "--parent", "root", suffix...).code != 0
                @test snapshot(a) == before
            end
            @test collect(keys(board(a, "show").nodes)) == [:root]
        end
        mktempdir() do root
            a, b = mkdir(joinpath(root, "a")), mkdir(joinpath(root, "b"))
            board(a, "create", "same")
            @test isempty(readdir(a))
            # The two children start independently, with no coordination through a registry.
            runs = [@async(tree(dir)) for dir in (a, b)]
            left, right = fetch.(runs)
            @test occursin(r"^watch\.b[0-9a-f]{12}7[0-9a-f]{3}[89ab][0-9a-f]{15}$", left.id)
            @test left.id != right.id
            @test left.label == right.label == "same"
            @test Set(String.(keys(left.nodes))) == Set(["root", "root.manager", "root.manager.worker"])
            @test left.nodes["root.manager.worker"].parent == "root.manager"
            @test length(unique([n.inbox for n in values(left.nodes)])) == 3
            @test all(n -> isdir(joinpath(a, n.inbox)), values(left.nodes))
            before = snapshot(a)
            @test board(a, "show").id == left.id
            @test snapshot(a) == before
            board(a, "create", "same", "--confirm")
            @test board(a, "show").id == left.id
            @test invoke(a, "create", "conflict", "--confirm").code != 0
            @test invoke(a, "add-node", "../outside", "--parent", "root", "--confirm").code != 0
            @test invoke(a, "add-node", "child", "--parent", "root.absent", "--confirm").code != 0
            @test invoke(a, "add-node", "root.manager.worker", "--parent", "root", "--confirm").code != 0
            @test board(a, "show").nodes == left.nodes

            c = mkdir(joinpath(root, "simultaneous"))
            warp_uuid = "12345678-1234-7123-8123-123456789abc"
            linked = ["create", "same", "--warp-uuid", warp_uuid, "--revision", "abc123", "--confirm"]
            creates = [@async(board(c, linked...)) for _ in 1:2]
            started = fetch.(creates)
            @test started[1].id == started[2].id
            @test started[1].id ∉ (left.id, right.id)
            view = board(c, "show")
            @test view.warp.uuid == warp_uuid
            @test view.warp.revision == "abc123"
            @test invoke(c, "create", "same", "--warp-uuid", warp_uuid, "--revision", "later", "--confirm").code != 0
            @test board(c, "show").warp == view.warp
        end
    end

    @testset "Routing and isolation" begin
        mktempdir() do root
            a, b, later = [mkdir(joinpath(root, name)) for name in ("a", "b", "later")]
            left, right = tree(a), tree(b)
            manager, worker = "root.manager", "root.manager.worker"
            runs = [@async(assign(dir, "root", manager, "inspect")) for dir in (a, b)]
            first, foreign = fetch.(runs)
            @test startswith(first, left.id * ".")
            @test startswith(foreign, right.id * ".")
            foreign_file = producer(b, manager, foreign)
            copy_path = joinpath(a, left.nodes[manager].inbox, basename(foreign_file))
            cp(foreign_file, copy_path)
            assert_signal(drain(a, manager), first)
            assert_signal(drain(b, manager), foreign)
            @test isempty(drain(a, manager))
            @test isempty(drain(a, "root"))
            @test invoke(a, reply_args(foreign)..., "--confirm").code != 0
            rm(copy_path)
            @test row(a, first).state == "delivered"
            @test invoke(a, assign_args("root", worker, "badroute")..., "--confirm").code != 0
            subjob = assign(a, manager, worker, "child")
            @test isempty(drain(a, manager))
            @test isempty(drain(b, worker))
            assert_signal(drain(a, worker), subjob)
            @test isfile(producer(a, worker, subjob))
            @test invoke(a, reply_args(subjob)..., "--confirm").code != 0
            write(joinpath(a, "proof.txt"), "verified child task")
            write(joinpath(b, "proof.txt"), "another board's evidence")
            @test invoke(a, reply_args(subjob; evidence="../b/proof.txt")..., "--confirm").code != 0
            result = reply(a, subjob)
            @test row(a, subjob).state == "produced"
            assert_signal(drain(a, manager), result)
            worker_file = producer(a, manager, result)
            duplicate = joinpath(dirname(worker_file), "duplicate.md")
            cp(worker_file, duplicate)
            @test invoke(a, review_args(result, "accepted", "verified")..., "--confirm").code != 0
            @test !isempty(board(a, "show").findings)
            rm(duplicate)
            board(a, review_args(result, "accepted", "verified")..., "--confirm")
            upward = reply(a, first)
            assert_signal(drain(a, "root"), upward)
            @test isempty(drain(b, "root"))
            fresh = tree(later)
            @test fresh.id ∉ (left.id, right.id)
            @test isempty(drain(later, "root"))
            @test isempty(board(later, "show").tasks)
            @test assign(later, "root", manager, "inspect") ∉ (first, foreign)
        end
        mktempdir() do root
            mkdir(joinpath(root, ".recur"))
            write(joinpath(root, ".recur", "config.toml"),
                  "[traits.trace_id]\nproducer_keywords = \"declare,announce\"\n")
            view = tree(root)
            write(joinpath(root, ".recur", "config.toml"),
                  "[traits.trace_id]\nproducer_keywords = \"different\"\n")
            @test board(root, "create", "same", "--confirm").id == view.id
            board(root, "add-node", "manager", "--parent", "root", "--confirm")
            @test board(root, "show").nodes == view.nodes
            assignment = assign(root, "root", "root.manager", "custom")
            write(joinpath(root, "proof.txt"), "verified")
            result = reply(root, assignment)
            alias = joinpath(root, view.nodes["root"].inbox, "alias.md")
            alias_role = only(setdiff(["announce", "declare"], [view.nodes["root"].producer_role]))
            write(alias, "$alias_role: $result\n")
            @test invoke(root, review_args(result, "accepted", "checked")..., "--confirm").code != 0
            @test !isempty(board(root, "show").findings)
            write(alias, "send: $result\n")
            board(root, review_args(result, "accepted", "checked")..., "--confirm")
            @test row(root, assignment).state == "accepted"
        end
    end

    @testset "Recovery and review" begin
        mktempdir() do a
            tree(a)
            worker = "root.manager.worker"
            old = assign(a, "root.manager", worker, "retry")
            assert_signal(drain(a, worker), old)
            assert_signal(board(a, "replay", worker, "--sequence", "1"), old)
            @test isempty(drain(a, worker))
            @test assign(a, "root.manager", worker, "retry") == old
            write(joinpath(a, "proof.txt"), "passed revision 1")
            write(joinpath(a, ".recur", "private-note.txt"), "private test input")
            @test invoke(a, reply_args(old; evidence="./.recur/private-note.txt")..., "--confirm").code != 0
            @test invoke(a, reply_args(old; evidence="./proof.txt")..., "--confirm").code == 0
            reply1 = reply(a, old)
            @test reply(a, old) == reply1
            new = assign(a, "root.manager", worker, "retry", 2)
            @test new != old
            @test invoke(a, review_args(reply1, "accepted", "obsolete")..., "--confirm").code != 0
            @test invoke(a, reply_args(new, 1)..., "--confirm").code != 0
            reply2 = reply(a, new, 2)
            args = review_args(reply2, "accepted", "independently checked proof")
            before = snapshot(a)
            board(a, args...)
            @test snapshot(a) == before
            # Two separate processes compete to apply the same completed result.
            # A busy contender can retry, but it must never commit a second decision.
            review_runs = [@async(invoke(a, args..., "--confirm")) for _ in 1:2]
            competed = fetch.(review_runs)
            successful = [JSON3.read(r.out).trace_id for r in competed if r.code == 0]
            @test !isempty(successful)
            receipt = only(unique(successful))
            for r in competed
                @test r.code == 0 || occursin("busy", lowercase(r.err))
            end
            @test board(a, args..., "--confirm").trace_id == receipt
            @test invoke(a, review_args(reply2, "blocked", "conflicting review")..., "--confirm").code != 0
            @test row(a, new).state == "accepted"
            # Losing a receipt must not allow the opposite decision to replace it.
            receipt_path = board(a, args..., "--confirm").path
            rm(joinpath(a, receipt_path))
            @test row(a, new).state == "unresolved"
            @test invoke(a, review_args(reply2, "blocked", "replacement")..., "--confirm").code != 0
            @test board(a, args..., "--confirm").trace_id == receipt
            @test row(a, new).state == "accepted"
        end
    end

    @testset "Operator inspection" begin
        mktempdir() do a
            tree(a)
            assigned = assign(a, "root", "root.manager", "investigate")
            @test row(a, assigned).state == "waiting"
            assert_signal(drain(a, "root.manager"), assigned)
            @test row(a, assigned).state == "delivered"
            write(joinpath(a, "proof.txt"), "observed discrepancy")
            result = reply(a, assigned)
            @test row(a, assigned).result == result
            args = review_args(result, "blocked", "revision mismatch")
            receipt = board(a, args..., "--confirm").trace_id
            before = snapshot(a)
            blocked = row(a, assigned)
            @test blocked.state == "blocked"
            @test blocked.reason == "revision mismatch"
            @test blocked.review == receipt
            @test isfile(producer(a, "root", result))
            ok, output, _ = run_recur(["trace-id", String(receipt), "-d", joinpath(a, "reviews"), "--json"])
            @test ok && length(JSON3.read(output).files) == 1
            ok, output, _ = run_recur(["watch", "topics", "-d", a, "--json"])
            @test ok && length(JSON3.read(output)) == 3
            @test snapshot(a) == before
            reviewed_id = assign(a, "root", "root.manager", "triage")
            reviewed_result = reply(a, reviewed_id)
            board(a, review_args(reviewed_result, "reviewed", "follow-up needed")..., "--confirm")
            @test row(a, reviewed_id).state == "reviewed"
            uncertain_id = assign(a, "root", "root.manager", "unconfirmed")
            uncertain_result = reply(a, uncertain_id)
            board(a, review_args(uncertain_result, "unresolved", "external outcome unknown")..., "--confirm")
            @test row(a, uncertain_id).state == "unresolved"
            @test row(a, uncertain_id).reason == "external outcome unknown"
            # Changing the evidence after review must be visible to a new reader.
            write(joinpath(a, "proof.txt"), "incompatible later revision")
            @test !isempty(board(a, "show").findings)
            @test row(a, assigned).state == "unresolved"
        end
    end

    if haskey(ENV, "WATCH_TEST_BIN")
        @testset "Interrupted board processes" begin
            hooked = ENV["WATCH_TEST_BIN"]
            mktempdir() do a
                board(a, "create", "interrupted setup", "--confirm")
                args = ["add-node", "branch", "--parent", "root", "--confirm"]
                @test invoke(a, args...; bin=hooked, fault="board-after-node-registration").code == 86
                @test collect(keys(board(a, "show").nodes)) == [:root]
                write(joinpath(a, ".recur", "config.toml"), "[traits.trace_id]\nproducer_keywords = \"newrole\"\n")
                node = board(a, args...)
                @test node.node == "root.branch"
                @test "publish" in board(a, "show").nodes["root.branch"].producer_keywords
                @test isempty(drain(a, "root.branch"))
            end
            mktempdir() do a
                @test invoke(a, "create", "same", "--confirm"; bin=hooked, fault="board-after-identity").code == 86
                manifest = read(joinpath(a, "watch.board.manifest.json"))
                board(a, "create", "same", "--confirm")
                @test read(joinpath(a, "watch.board.manifest.json")) == manifest
                @test isempty(drain(a, "root"))
            end
            for point in ("board-before-publish", "board-after-publish", "before-commit", "after-commit",
                          "board-before-review", "board-after-review")
                @testset "$point" begin
                    mktempdir() do a
                        tree(a)
                        manager = "root.manager"
                        args = assign_args("root", manager, "recover")
                        if occursin("publish", point)
                            @test invoke(a, args..., "--confirm"; bin=hooked, fault=point).code == 86
                        end
                        assigned = board(a, args..., "--confirm").trace_id
                        if occursin("commit", point)
                            @test invoke(a, "drain", manager, "--confirm"; bin=hooked, fault=point).code == 86
                        end
                        if point == "after-commit"
                            assert_signal(board(a, "replay", manager, "--sequence", "1"), assigned)
                            @test isempty(drain(a, manager))
                        else
                            assert_signal(drain(a, manager), assigned)
                        end
                        write(joinpath(a, "proof.txt"), "recoverable result")
                        returned = reply(a, assigned)
                        review = review_args(returned, "accepted", "checked")
                        if occursin("review", point)
                            @test invoke(a, review..., "--confirm"; bin=hooked, fault=point).code == 86
                        end
                        receipt = board(a, review..., "--confirm").trace_id
                        @test board(a, review..., "--confirm").trace_id == receipt
                        @test row(a, assigned).state == "accepted"
                        @test length(board(a, "show").tasks) == 1
                    end
                end
            end
        end
    end
end
