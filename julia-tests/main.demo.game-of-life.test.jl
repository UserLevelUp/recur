using Test
include(joinpath(@__DIR__, "..", "demos", "game-of-life", "demo.life.replay.jl"))

# consumer: demo.life.replay
@testset "Game of Life layer replay" begin
    mktempdir() do root
        LifeReplay.record_blinker(root)
        recur = isdefined(@__MODULE__, :RECUR_BIN) ? RECUR_BIN : get(ENV, "RECUR_BIN", "recur")
        horizontal = [".....", ".....", ".###.", ".....", "....."]
        vertical = [".....", "..#..", "..#..", "..#..", "....."]
        before = Dict(name => read(joinpath(root, name)) for name in readdir(root))
        for (generation, expected) in [(0, horizontal), (1, vertical), (2, horizontal), (1, vertical)]
            result = LifeReplay.read_frame(root, generation, recur)
            @test result.rows == expected
            @test sort(basename.(result.paths)) == ["life.board.json", "life.frame.g$generation.cells.json"]
        end
        @test before == Dict(name => read(joinpath(root, name)) for name in readdir(root))
    end
end
