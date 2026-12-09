# defines: demo.life.replay
# consumer: main.improvement.37.replay
module LifeReplay

using JSON3

function next_generation(cells, side)
    neighbors = Dict{Tuple{Int,Int},Int}()
    for (row, col) in cells, dr in -1:1, dc in -1:1
        (dr, dc) == (0, 0) && continue
        pos = (row + dr, col + dc)
        if 1 <= pos[1] <= side && 1 <= pos[2] <= side
            neighbors[pos] = get(neighbors, pos, 0) + 1
        end
    end
    return Set(pos for (pos, count) in neighbors if count == 3 || (count == 2 && pos in cells))
end

function record_blinker(root)
    side = 5
    write(joinpath(root, "life.board.json"), JSON3.write((kind="board", side=side)))
    cells = Set([(3, 2), (3, 3), (3, 4)])
    for generation in 0:2
        record = (kind="cells", generation=generation, cells=sort!(collect(cells)))
        write(joinpath(root, "life.frame.g$generation.cells.json"), JSON3.write(record))
        cells = next_generation(cells, side)
    end
end

function collect_paths!(paths, node)
    path = get(node, :path, nothing)
    isnothing(path) || push!(paths, String(path))
    foreach(child -> collect_paths!(paths, child), node.children)
    return paths
end

function read_frame(root, generation, recur)
    # Both tree queries share one root. Merge supplies the renderer's input manifest.
    board = read(`$recur tree life.board --sep . -d $root --json`, String)
    frame = read(`$recur tree life.frame.g$generation --sep . -d $root --json`, String)
    inputs = IOBuffer(board * "\n" * frame)
    merged = read(pipeline(inputs, `$recur merge --stdin --base life --sep . --sep . --json`), String)
    paths = collect_paths!(String[], JSON3.read(merged))
    records = [JSON3.read(read(joinpath(root, path), String)) for path in paths]
    layout = only(r for r in records if r.kind == "board")
    live = only(r for r in records if r.kind == "cells" && r.generation == generation)
    cells = Set((Int(c[1]), Int(c[2])) for c in live.cells)
    rows = [join((r, c) in cells ? '#' : '.' for c in 1:layout.side) for r in 1:layout.side]
    return (; paths, rows)
end

function play(recur=get(ENV, "RECUR_BIN", "recur"))
    mktempdir() do root
        record_blinker(root)
        for generation in 0:2
            frame = read_frame(root, generation, recur)
            if stdout isa Base.TTY && generation > 0
                sleep(0.7)
                print("\e[6A")
            end
            println("Generation ", generation)
            foreach(println, frame.rows)
        end
    end
end

end

if abspath(PROGRAM_FILE) == @__FILE__
    LifeReplay.play()
end
