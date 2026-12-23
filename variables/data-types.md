Two data type subsets: scalar and compound

Rust is a statically typed language, which means that it must know the types of all variables at compile time.

The compiler can usually infer what type we want to use based on the value and how we use it. In cases when many types are possible, such as when we converted a `String` to a numeric type using `parse`, we must add a type annotation, like this:
```
let guess: u32 = "42".parse().expect("Not a number!");
```

If we don’t add the `: u32` type annotation shown in the preceding code, Rust will display the following error, which means the compiler needs more information from us to know which type we want to use:
```
$ cargo build
   Compiling no_type_annotations v0.1.0 (file:///projects/no_type_annotations)
error[E0284]: type annotations needed
 --> src/main.rs:2:9
  |
2 |     let guess = "42".parse().expect("Not a number!");
  |         ^^^^^        ----- type must be known at this point
  |
  = note: cannot satisfy `<_ as FromStr>::Err == _`
help: consider giving `guess` an explicit type
  |
2 |     let guess: /* Type */ = "42".parse().expect("Not a number!");
  |              ++++++++++++

For more information about this error, try `rustc --explain E0284`.
error: could not compile `no_type_annotations` (bin "no_type_annotations") due to 1 previous error
```

--- 

## Scalar Types
A scalar type represents a single value. Rust has four primary scalar types: integers, floating-point numbers, Booleans, and characters.

### For integer 
it has 2 thing first `signed` - `i` or `unsigned` - `u`, and then length from `8 bits` to `128 bits`.

there is Architecture-dependent length:  
- `isize` - for signed integer
- `usize` - for unsigned integer

here `size` of the integer will be taken based on architecture of system on which code is running.

Signed numbers are stored using two’s complement representation.

### For floating-point types

- Rust also has two primitive types for floating-point numbers, which are numbers with decimal points.
- Rust’s floating-point types are f32 and f64, which are 32 bits and 64 bits in size, respectively.
- The default type is f64 because on modern CPUs, it’s roughly the same speed as f32 but is capable of more precision. 
- All floating-point types are signed.

Floating-point numbers are represented according to the IEEE-754 standard.

Integer division truncates toward zero to the nearest integer.

### For boolean type

- Boolean type in Rust has two possible values: `true` and `false`.
- Booleans are one byte in size.
- The Boolean type in Rust is specified using `bool`.

### For character type

Rust’s `char` type is the language’s most primitive alphabetic type.

Note that we specify `char` literals with single quotation marks, as opposed to `string` literals, which use double quotation marks. Rust’s `char` type is 4 bytes in size and represents a Unicode scalar value, which means it can represent a lot more than just ASCII. Accented letters; Chinese, Japanese, and Korean characters; emojis; and zero-width spaces are all valid `char` values in Rust.

## Compound types

### Tuple type

- A tuple is a general way of grouping together a number of values with a variety of types into one compound type. 
- Tuples have a fixed length: Once declared, they cannot grow or shrink in size.

We create a tuple by writing a comma-separated list of values inside parentheses. Each position in the tuple has a type, and the types of the different values in the tuple don’t have to be the same.

```
fn main() {
    let tup: (i32, f64, u8) = (500, 6.4, 1);
}
```

The variable tup binds to the entire tuple because a tuple is considered a single compound element. To get the individual values out of a tuple, we can use pattern matching to destructure a tuple value, like this:

```
fn main() {
    let tup = (500, 6.4, 1);

    let (x, y, z) = tup;

    println!("The value of y is: {y}");
}
```

We can also access a tuple element directly by using a period (.) followed by the index of the value we want to access. For example:

```
fn main() {
    let x: (i32, f64, u8) = (500, 6.4, 1);

    let five_hundred = x.0;

    let six_point_four = x.1;

    let one = x.2;
}
```

The tuple without any values has a special name, unit. This value and its corresponding type are both written `()` and represent an empty value or an empty return type. Expressions implicitly return the unit value if they don’t return any other value.

### Array type

- Unlike a tuple, every element of an array must have the same type.
- Unlike arrays in some other languages, arrays in Rust have a fixed length.

```
fn main() {
    let a = [1, 2, 3, 4, 5];
}
```

Arrays are useful when we want our data allocated on the stack, the same as the other types we have seen so far, rather than the heap.

We write an array’s type using square brackets with the type of each element, a semicolon, and then the number of elements in the array, like so:

```
let a: [i32; 5] = [1, 2, 3, 4, 5];
```

Here, i32 is the type of each element. After the semicolon, the number 5 indicates the array contains five elements.

We can also initialize an array to contain the same value for each element by specifying the initial value, followed by a semicolon, and then the length of the array in square brackets, as shown here:

```
let a = [3; 5];
```

The array named `a` will contain `5` elements that will all be set to the value `3` initially. This is the same as writing let `a = [3, 3, 3, 3, 3];` but in a more concise way.

An array is a single chunk of memory of a known, fixed size that can be allocated on the stack. We can access elements of an array using indexing, like this:

```
fn main() {
    let a = [1, 2, 3, 4, 5];

    let first = a[0];
    let second = a[1];
}
```
