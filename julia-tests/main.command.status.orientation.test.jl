# consumer: main.command.status.orientation.cli
if !isdefined(@__MODULE__, :run_recur)
    include("runtests.setup.jl")
end

@testset "Recorded status navigation" begin
    mktempdir() do root
        binary = abspath(RECUR_BIN)
        function invoke(args; cwd=root)
            out, err = IOBuffer(), IOBuffer()
            p = run(pipeline(ignorestatus(Cmd(Cmd([binary; String.(args)]); dir=cwd)), stdout=out, stderr=err))
            (success(p), String(take!(out)), String(take!(err)))
        end
        function report(args=String[])
            ok, out, err = invoke(["status"; args; "--json"])
            @test ok && isempty(err)
            JSON3.read(out)
        end
        function put(path, bytes=UInt8[0xff, 0x00, 0x31])
            full = joinpath(root, path)
            mkpath(dirname(full))
            write(full, bytes)
        end
        snapshot() = Dict(relpath(joinpath(d, f), root) => read(joinpath(d, f))
                          for (d, _, files) in walkdir(root) for f in files)
        samples = ["main.sound.a.current.md", "main.sound.b.current.md",
                   "main.sound.c.complete.md", "main.art.x.todo.md", "README.md"]
        foreach(f -> put(joinpath("status", f)), reverse(samples))
        before = snapshot()
        data = report()
        @test data.schema == "recur-status-overview-v1"
        @test data.scope.effective_root == "status"
        @test data.coverage.complete && data.coverage.artifact_body_reads == 0
        @test data.record_count == 4 && data.presentation.total == 2
        sound = first(data.rows)
        @test collect(sound.subject_segments) == ["main", "sound"]
        @test sound.record_count == 3 && sound.evidence_kind == "recorded_marker"
        @test Dict(m.marker => m.count for m in sound.markers) == Dict("current"=>2, "complete"=>1)
        @test sound.sample_path == "status/main.sound.a.current.md"
        @test read(joinpath(root, sound.sample_path)) == before[normpath(sound.sample_path)]
        @test collect(sound.next_argv) == ["recur","status","main.sound"]
        ok, out, err = invoke([String.(sound.next_argv[2:end]); "--json"])
        @test ok && isempty(err)
        @test [r.path for r in JSON3.read(out).rows] == ["status/" * f for f in samples[1:3]]
        ok, out, err = invoke(["status"])
        @test ok && isempty(err) && occursin("4 distinct record paths", out) && occursin("recur status main.sound", out)
        @test before == snapshot()
        # Reversing creation order produces identical presentations.
        original = invoke(["status", "--json"])[2]
        for f in samples
            rm(joinpath(root, "status", f))
        end
        foreach(f -> put(joinpath("status", f)), samples)
        @test original == invoke(["status", "--json"])[2]
        put("status/main.soundtrack.x.current.md")
        filtered = report(["--marker","current","-d",".","--max-entries","80"])
        @test filtered.record_count == 3 && filtered.presentation.total == 2
        next = String.(first(filtered.rows).next_argv)
        @test next == ["recur","status","main.sound","--marker","current","-d",".","--max-entries","80"]
        ok, out, _ = invoke(next[2:end])
        @test ok && all(occursin("status/" * f, out) for f in samples[1:2]) && !occursin("soundtrack", out)
        ok, out, _ = invoke([next[2:end]; "--json"])
        @test ok && JSON3.read(out).record_count == filtered.rows[1].record_count == 2
        @test report(["main.sound","--marker","todo"]).record_count == 0
        partial = report(["--max-entries","1"])
        @test !partial.coverage.complete && partial.record_count == 0
        @test only(partial.diagnostics).code == "entry_budget"
        @test occursin("unknown", invoke(["status","--max-entries","1"])[2])
        @test invoke(["files", "**.current", "-d", "status", "--json"])[1]
        @test invoke(["tree", "main.sound", "-d", "status"])[1]
        ok, out, _ = invoke(["stats", "main.sound.**", "-d", "status", "--json"])
        @test ok && JSON3.read(out).total_files == 3

        put("status/extra_sound_current.md")
        explicit = report(["--sep","_"])
        @test only(explicit.rows).subject == "extra_sound"
        @test only(explicit.rows).next_argv[end-1:end] == ["--sep","_"]

        put(".recur/config.toml", "[status]\ndir='work queue'\nsep='_'\ncurrent_suffix='_open.md'\ntodo_suffix='_needs_open.md'\n")
        put("work queue/main_sound_a_open.md")
        put("work queue/main_sound_b_needs_open.md")
        put("work queue/main_sound_c_recurring.md")
        scoped = report(["main_sound","--marker","needs_open"])
        @test only(scoped.rows).path == "work queue/main_sound_b_needs_open.md"
        @test only(scoped.rows).classification == "todo"
        @test only(scoped.rows).source == "status.todo_suffix"
        custom = report(["--marker","recurring"])
        @test only(only(custom.rows).markers).classification == "observed"
        @test !report(["-d","status"]).scope.designated_status_lane
        @test !invoke(["status","-d","missing"])[1]
        put(".recur/config.toml","[broken")
        @test !invoke(["status"])[1]
    end
end
