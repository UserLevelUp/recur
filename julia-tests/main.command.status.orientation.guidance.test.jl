# consumer: main.command.status.orientation.review
# Run explicitly from the Recur checkout to verify the expert playbook against real artifacts.
using Test, JSON3
let root = normpath(joinpath(@__DIR__, ".."))
    cli = get(ENV, "RECUR_BIN", joinpath(root,"target",get(ENV,"RECUR_PROFILE","release-safe"),Sys.iswindows() ? "recur.exe" : "recur"))
    cmd(args) = Cmd(Cmd([cli; String.(args)]); dir=root)
    query(args) = JSON3.read(read(cmd(args),String))
    function paths(node)
        found = String[]
        haskey(node,:path) && push!(found,replace(node.path,'\\'=>'/'))
        for child in get(node,:children,[])
            append!(found,paths(child))
        end
        found
    end
    @testset "Status expert guidance" begin
        overview = query(["status","--marker","current","-d","warps","--json"])
        @test overview.coverage.complete
        subject = only(r for r in overview.rows if r.subject == "main.command")
        rows = query([String.(subject.next_argv[2:end]); "--all"; "--json"])
        @test rows.record_count == subject.record_count
        initial = only(r for r in rows.rows if r.path == "main.command.status.orientation.initial.current.md")
        @test initial.evidence_kind == "recorded_marker"
        @test occursin("consumer: main.command.status.orientation",read(joinpath(root,"warps",initial.path),String))
        live = query(["warp","merge","main.command.status.orientation","--json"])
        baseline = only(g for g in live.gate_evidence if g.slice_id == "slice-0")
        @test baseline.status == "declared" && baseline.satisfied
        @test only(baseline.evidence).reference == "warps/" * initial.path
        for (topic, scopes, expected) in [
            ("main.improvement.37.replay",["README.CORE.IMPROVEMENT37","SKILL","recur-playbook","recur-expert.recur"],
             ["README.CORE.IMPROVEMENT37.md","recur-expert/SKILL.md","julia-expert/references/recur-playbook.md","docs/recur-expert.recur.md"]),
            ("demo.life.replay",["demo.life.replay","main.demo.game-of-life.test"],
             ["demos/game-of-life/demo.life.replay.jl","julia-tests/main.demo.game-of-life.test.jl"])]
            reports = [read(cmd(["trace-id",topic,"--scope",s,"--format","full","--json"]),String) for s in scopes]
            for report in reports
                r = JSON3.read(report)
                edges = vcat(r.define,r.produce,r.consume,r.trigger)
                @test any(e -> e.line_number > 0 && occursin(topic,e.line),edges)
            end
            merged = JSON3.read(read(pipeline(cmd(["merge","--stdin","--base","replay","--json"]),
                                              stdin=IOBuffer(join(reports,"\n"))),String))
            @test Set(replace.(paths(merged), r"^\./" => "")) == Set(expected)
            @test all(isfile(joinpath(root,p)) for p in expected)
        end
        for (id,fixture,state) in [("demo.release","complete","complete"),("demo.partial","partial","incomplete")]
            projection = query(["warp","merge",id,"-d","julia-tests/fixtures/warp-bubble-v1/"*fixture,"--json"])
            @test projection.state == state
            @test any(g -> g.satisfied && any(e->!isempty(e.reference),g.evidence),projection.gate_evidence)
        end
    end
end
