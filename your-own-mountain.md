## Your Own Mountain
*SDP 2026-10-19*

All code calls other code. We can prepare much in advance from experience, and common components should be reusable.

This is wish list, not a hard list of requirements before you can start.

Not all this has to be written beforehand. Searching for good libraries in your chosen language is a good preparation.

### Parsing and general problem layout
Have a strategy to parse the input file. IO can be quite cumbersome, with many error cases we do not care about for these programs.

Rust: `include_str!()` is very handy.

We know there will be two parts, so can set up a problem template file in advance.

### Iteration
Many languages has an `itertools` (name originates with Python) package with extended iterator support. These are obviously not impossible to write yourself, but these packages are often very good.

- Cartesian product
- Circular windows
- Only unique elements

### Vectors
Two- or three-element vectors are very common parts of AoC problems, usually for a position. A good vector library simplifies this a lot. Writing a simple vector library is not very hard, but it needs a strategy to not reimplement everything for different element counts (2,3,4) and data types (f64,i64). Implement the 2d float case, then grab a library.

### Grids
A very common data structure for AoC is the rectangular array. Choice between row-first or column-first representation doesn't really matter.

Accessors: Cell, row, column

Mutators: rotate left/right/up/down, transpose, rotate, flip

Algorithms: Cell neighbors, stepping (with or without wrapping)

### Graphs
A graph models nodes and edges between them. Many problems can be reduced to a graph problem, making them very powerful.

Rust: Graphs can be tricky, but doing them with arena allocated nodes and edges + indices instead of true references makes it easier to pass the borrow checker.

Both vertices and edges should be able to optionally hold data.

Directed vs undirected: both are needed.

#### Graph algorithms
UnionFind for spanning trees

Dijkstras/A* for pathfinding

It can be hard to write these general enough for the curveballs AoC often adds, but having an implementation to start with is always a good idea.

### Complexity and performance
When making your own data structures and algorithms, focus on the complexity. Rarely should you worry about the scalar factor if the complexity is good.

Far more important is expressivity and versatility in your APIs. All different classes should be able to work together. For example, if you have a Vec2 class for representing integer positions, a Grid class should be able to index on it without glue code.
