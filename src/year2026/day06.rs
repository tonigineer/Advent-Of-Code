//! # Obscured Airfield
//!
//! BFS for Part 1 was not enough for Part 2. One grid possibility was needed.
//! Linear combination in Part 2 was key, go right back to school, Toni!

use crate::common::grid::Grid;
use crate::common::parse::ParseInteger;
use crate::common::position::Position;

pub fn parse(input: &str) -> Grid<usize> {
    let mut vertices = vec![[0; 4]; 3000];
    let mut edges = vec![0; 3000];

    for line in input.lines() {
        let mut verts = line.parse_uint_iter::<usize>();
        let start = verts.next().unwrap();
        for end in verts {
            vertices[start][edges[start]] = end;
            edges[start] += 1;

            vertices[end][edges[end]] = start;
            edges[end] += 1;
        }
    }

    // Assumption: Grid is quadratic
    let size = edges.iter().filter(|&&e| e > 0).count().isqrt();
    let mut grid = Grid::<usize>::new(size, size);
    let mut visited = vec![false; 3000];

    // Build grid from arbitrary corner
    let mut vertex = edges.iter().position(|&e| e == 2).unwrap();
    grid[Position::new(0, 0)] = vertex;
    visited[vertex] = true;

    // Start with one edge, then left to right, top to bottom
    for x in 1..size {
        vertex = *vertices[vertex].iter().find(|&&v| edges[v] <= 3 && !visited[v]).unwrap();
        grid[Position::new(x as i32, 0)] = vertex;
        visited[vertex] = true;
    }

    for y in 0..(size - 1) {
        for x in 0..size {
            vertex = *vertices[grid[Position::new(x as i32, y as i32)]]
                .iter()
                .find(|&&v| !visited[v])
                .unwrap();
            grid[Position::new(x as i32, (y + 1) as i32)] = vertex;
            visited[vertex] = true;
        }
    }

    grid
}

pub fn part1(grid: &Grid<usize>) -> usize {
    let center_pos = Position::new(grid.width() / 2, grid.height() / 2);
    grid[center_pos]
}

pub fn part2(grid: &Grid<usize>) -> String {
    // Using https://en.wikipedia.org/wiki/Linear_combination. A 2D-vector can
    // be represented by two basis vectors: a * t + b * u = v. Finding a and b
    // in our distorted grid, while then applying those to the given positions
    // to find the target.
    //
    // [ tx ux ] * [ a ] = [ vx ]
    // [ ty uy ] [ b ] [ vy ]
    //
    // A * x = b
    // x = A⁻¹ * b
    // A⁻¹ = ___1___ * adj(A)
    // det(A)
    //
    // A = [ a b ]
    // [ c d ]
    // det(A) = a * d - b * c
    // adj(A) = [ d -b ]
    // [ -c a ]
    //
    // [ a ] = ________1________ * [ uy -ux ] * [ vx ]
    // [ b ] tx * uy - ux * ty [ -ty tx ] [ vy ]

    let [mut x, mut y, mut z] =
        [Position::new(47, 30), Position::new(29, 59), Position::new(56, 35)];
    let mut target = 2026;

    // Additional test parameter
    if grid.width() == 3 {
        [x, y, z] = [Position::new(11, 20), Position::new(10, 22), Position::new(12, 20)];
        target = 7;
    }

    let [j, k, l, m] = [1, 2, 3, target].map(|v| grid.search(v).unwrap());
    let [t, u, v] = [k, l, m].map(|p| p - j);

    let det = t.x * u.y - u.x * t.y;
    // Note: Do integer division in last step. Here it may be zero.
    let a = u.y * v.x - u.x * v.y; // / det;
    let b = -t.y * v.x + t.x * v.y; // / det;

    format!(
        "{},{}",
        x.x + ((y.x - x.x) * a + (z.x - x.x) * b) / det,
        x.y + ((y.y - x.y) * a + (z.y - x.y) * b) / det
    )
}
