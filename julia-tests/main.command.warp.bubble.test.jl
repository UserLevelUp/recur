"""Executable contract for compositional Warp bubble maps and Slice layers."""

include("runtests.setup.jl")

const WARP_BUBBLE_FIXTURE_ROOT = joinpath(@__DIR__, "fixtures", "warp-bubble-v1")

@testset "recur warp bubble composition" begin
    @testset "map exposes the declared final bubble" begin
        root = joinpath(WARP_BUBBLE_FIXTURE_ROOT, "complete")
        success, output, error_output = run_recur([
            "warp", "map", "demo.release", "-d", root, "--json",
        ])

        @test success
        @test error_output == ""
        map = JSON3.read(output)
        @test String(map["schema"]) == "warp-bubble-map-view-v1"
        @test String(map["manifest_schema"]) == "warp-bubble-map-v1"
        @test String[entry["slice_id"] for entry in map["required_slices"]] == [
            "alpha", "beta", "gamma",
        ]
    end

    @testset "accepted layers self-report complete coverage" begin
        root = joinpath(WARP_BUBBLE_FIXTURE_ROOT, "complete")
        success, output, error_output = run_recur([
            "warp", "merge", "demo.release", "-d", root, "--json",
        ])

        @test success
        @test error_output == ""
        merged = JSON3.read(output)
        @test String(merged["schema"]) == "warp-bubble-projection-v1"
        @test String(merged["state"]) == "complete"
        @test Int(merged["counts"]["required"]) == 3
        @test Int(merged["counts"]["covered"]) == 3
        @test String.(merged["covered"]) == ["alpha", "beta", "gamma"]
        @test isempty(merged["pending"])

        success, status_output, _ = run_recur([
            "warp", "status", "demo.release", "-d", root, "--json",
        ])
        @test success
        status = JSON3.read(status_output)
        @test String(status["verdict"]) == "optimum"
        @test String(status["bubble"]["state"]) == "complete"
    end

    @testset "missing layers remain visible without imposing order" begin
        root = joinpath(WARP_BUBBLE_FIXTURE_ROOT, "partial")
        success, output, error_output = run_recur([
            "warp", "merge", "demo.partial", "-d", root, "--json",
        ])

        @test success
        @test error_output == ""
        merged = JSON3.read(output)
        @test String(merged["state"]) == "incomplete"
        @test String.(merged["covered"]) == ["alpha"]
        @test String.(merged["pending"]) == ["beta"]

        success, status_output, _ = run_recur([
            "warp", "status", "demo.partial", "-d", root, "--json",
        ])
        @test success
        status = JSON3.read(status_output)
        @test String(status["verdict"]) == "sub_optimum"
        @test "incomplete-warp-coverage" in String[
            residual["name"] for residual in status["residuals"]
        ]
    end

    @testset "historical selection settles only on a complete Warp" begin
        mktempdir() do root
            source = joinpath(WARP_BUBBLE_FIXTURE_ROOT, "complete")
            map_name = "demo.release.warp-map.json"
            map = JSON3.read(read(joinpath(source, map_name), String), Dict{String,Any})
            for name in filter(n -> endswith(n, ".warp-layer.json"), readdir(source))
                cp(joinpath(source, name), joinpath(root, name))
            end
            function with_selection(selection)
                map["current_slice"] = selection
                path = joinpath(root, map_name)
                bytes = JSON3.write(map)
                write(path, bytes)
                ok, output, stderr = run_recur(["warp", "show", "demo.release", "-d", root, "--json"])
                @test ok && isempty(stderr)
                @test read(path, String) == bytes
                JSON3.read(output)
            end
            complete = with_selection("alpha")
            @test complete.state == "complete" && complete.counts.covered == 3
            @test complete.current_slice === nothing
            @test isempty(complete.warnings)
            invalid = with_selection("unrecognized")
            @test invalid.state == "complete" && invalid.current_slice === nothing
            @test any(occursin("unrecognized", warning) for warning in invalid.warnings)

            other_root = joinpath(root, "pending")
            mkpath(other_root)
            empty_map = Dict("schema"=>"warp-bubble-map-v1", "warp_id"=>"test.pending",
                "required_slices"=>map["required_slices"])
            for (selected, ready) in (("gamma", false), ("alpha", true))
                empty_map["current_slice"] = selected
                write(joinpath(other_root, "test.pending.warp-map.json"), JSON3.write(empty_map))
                ok, output, _ = run_recur(["warp", "show", "test.pending", "-d", other_root, "--json"])
                @test ok
                projection = JSON3.read(output)
                @test projection.state == "incomplete" && projection.counts.covered == 0
                @test projection.current_slice == (ready ? selected : nothing)
                @test isempty(projection.warnings) == ready
            end
        end
    end

    @testset "incompatible accepted results visibly explode" begin
        root = joinpath(WARP_BUBBLE_FIXTURE_ROOT, "exploded")
        success, output, error_output = run_recur([
            "warp", "merge", "demo.explosion", "-d", root, "--json",
        ])

        @test success
        @test error_output == ""
        merged = JSON3.read(output)
        @test String(merged["state"]) == "exploded"
        @test Int(merged["counts"]["conflicting"]) == 1
        @test String(merged["conflicts"][1]["slice_id"]) == "alpha"

        success, status_output, _ = run_recur([
            "warp", "status", "demo.explosion", "-d", root, "--json",
        ])
        @test success
        status = JSON3.read(status_output)
        @test String(status["verdict"]) == "blocked"
        @test String(status["bubble"]["state"]) == "exploded"
    end
end
