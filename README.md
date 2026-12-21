# Rust

Check rust and cargo version
```
rustc --version
cargo --version
```

Create and run cargo project 
```
cargo new rust-learning
cd rust-learning
cargo run
```

To compile and run rust file
-
* Rust files always end with the .rs extension. If file name contains more than one word then convention is to use an underscore to separate them. For example, use hello_world.rs rather than helloworld.rs.

```
rustc main.rs
./main
```
**Executable always start with main function.**

---
`let` is used to create variable.
variables are immutable by default.
To make it mutable we use `mut` keyword.

```let mut a:i32 = 5;```

here `a` is variable name and `i32` is data type of 32 bit signed integer.

---
```
let x:i32 = 5;
let y:i32 = 10;

println!("x = {x} and y + 2 = {}", y + 2);
```
The {} set of curly brackets is a placeholder: 
* Think of {} as little crab pincers that hold a value in place.
* When printing the value of a variable, the variable name can go inside the curly brackets.
* When printing the result of evaluating an expression, place empty curly brackets in the format string, then follow the format string with a comma-separated list of expressions to print in each empty curly bracket placeholder in the same order.

--- 

Crate is a collection of Rust source code files. (think of it like library or package)

---

**Unlike C++ `(cin >> n)`, Rust always reads standard input as text first, so you must explicitly convert it.**

The user must press `enter` to satisfy **`read_line`**.

---

Use `--vcs none` so Cargo doesn't create another nested `.git` repository:

```
cargo new new-project --vcs none
```
