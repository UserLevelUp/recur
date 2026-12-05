# Core prefix inventory and selected-ending pipeline acceptance (no demos).
if !isdefined(@__MODULE__, :run_recur)
    include("runtests.setup.jl")
end

@testset "tree prefix inventory" begin
    mktempdir() do root
        mkpath(joinpath(root, "docs"))
        mkpath(joinpath(root, "src"))
        mkpath(joinpath(root, ".recur"))
        write(joinpath(root, ".recur", "config.toml"),
              "[docs]\ndir='docs'\nsep='.'\n[src]\ndir='src'\nsep='_'\n")
        names = ["docs/main.command.tree.complete.md", "src/main_command_trace_completed.rs",
                 "docs/main.lang.current.md", "docs/demo.board.current.md"]
        for name in names
            write(joinpath(root, split(name, '/')...), "fixture\n")
        end
        before = Dict(name => read(joinpath(root, split(name, '/')...)) for name in names)
        query(args) = run_recur(vcat(["tree"], args, ["-d", root, "--json"]))
        ok, text, err = query(["--pre", "--count", "--show-dirs", "--show-sep"])
        @test ok
        @test isempty(err)
        data = JSON3.read(text)
        @test data.schema == "recur-tree-prefixes-v1"
        # Match legacy tree discovery, which also visits .recur/config.toml.
        @test data.counts.valid_files == 5
        @test data.coverage.complete
        mainrow = only(filter(r -> r.name == "main", data.prefixes))
        @test mainrow.file_count == 3
        @test mainrow.share_percent == 60
        @test collect(mainrow.segments) == ["main"]
        @test [l.directory for l in mainrow.locations] == ["docs", "src"]
        @test sort([s.separator for s in mainrow.separators]) == [".", "_"]
        @test all(s.origin == "config" for s in mainrow.separators)
        alias_ok, alias_text, _ = query(["--prefixes", "--count", "--show-dirs", "--show-sep"])
        @test alias_ok
        @test JSON3.read(alias_text) == data
        bare_ok, bare_text, _ = query(["--count", "--show-dirs", "--show-sep"])
        @test bare_ok
        @test JSON3.read(bare_text) == data

        ok, text, _ = query(["main.command", "--pre"])
        @test ok
        child = JSON3.read(text)
        @test [r.name for r in child.prefixes] == ["trace", "tree"]
        @test collect(child.base_segments) == ["main", "command"]
        @test all(collect(r.segments)[1:2] == ["main", "command"] for r in child.prefixes)
        @test !haskey(child.prefixes[1], :locations)

        # Select with each lane's separator, then pass the emitted real paths once.
        selected = String[]
        for (sub, pattern, sep) in [("docs", "**.complete", "."), ("src", "**_completed", "_")]
            ok, text, _ = run_recur(["files", pattern, "-d", joinpath(root, sub), "--sep", sep, "--json"])
            @test ok
            paths = String.(JSON3.read(text))
            @test length(paths) == 1
            append!(selected, paths)
        end
        input = IOBuffer(join(vcat(selected, selected), "\n") * "\n")
        output = IOBuffer()
        process = run(pipeline(ignorestatus(`$RECUR_BIN tree --pre --stdin --show-dirs -d $root --json`),
                               stdin=input, stdout=output))
        @test success(process)
        selection = JSON3.read(String(take!(output)))
        @test selection.counts.valid_files == 2
        @test only(selection.prefixes).file_count == 2
        @test length(only(selection.prefixes).locations) == 2

        write(joinpath(root, "docs", "main..strange.md"), "bad name\n")
        ok, text, _ = query(["main", "--pre"])
        @test ok
        malformed = JSON3.read(text)
        @test !malformed.coverage.complete
        @test malformed.counts.invalid_files == 1
        @test any(d.code == "empty_segment" for d in malformed.diagnostics)
        @test all(!isempty(r.name) for r in malformed.prefixes)
        @test all(read(joinpath(root, split(name, '/')...)) == bytes for (name, bytes) in before)

        ok, text, _ = query(["absent", "--pre"])
        @test ok
        @test isempty(JSON3.read(text).prefixes)
        ok, _, _ = query(["**", "--pre"])
        @test !ok
    end
end
