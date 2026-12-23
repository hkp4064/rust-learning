fn main() {
    let mut x = 5;
    println!("The value of x is: {x}");
    x = 6;
    println!("The value of x is: {x}");

    // constant
    const THREE_HOURS_IN_SECONDS: i32 = 60 * 60 * 3;
    println!("constant value is {THREE_HOURS_IN_SECONDS}");

    // shadowing
    let x = 5;
    println!("value of first x is {x}");
    // x = 5
    let x = x + 1;
    println!("value of second x is {x}");
    // x = 6
    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}");
        // x = 12
    }
    // x gets outer scope last value, x = 6
    println!("The value of x is: {x}");

    // floating types
    let p = 2.0; // f64
    let q: f32 = 3.0; // f32
    println!("p: {p} and q: {q}");

    let quotient = 56.7 / 32.2;
    println!("56.7 / 32.2 = {quotient}");

    let truncated_negative = -5 / 3;
    let truncated_positive = 5 / 3;
    println!("-5 / 3 = {truncated_negative}"); // results -1 not -2
    println!("5 / 3  = {truncated_positive}"); // results 1 not 2

    // boolean
    let t = true;
    let f: bool = false;
    println!("possible values of boolean {t} and {f}.");

    // character
    let c = 'z';
    let z: char = 'Z';
    let emoji = '🙂';
    println!("char can be small like {c}, capital like {z} or emoji like {emoji}");

    let tup = (500, 6.4, 1);
    let (_x, y, _z) = tup;
    println!("The value of y is: {y}");

    let x: (i32, f64, u8) = (500, 6.4, 1);

    let _five_hundred = x.0;
    let _six_point_four = x.1;
    let _one = x.2;

    // array
    let _a = [1, 2, 3, 4, 5];
    let a: [i32; 5] = [1, 2, 3, 4, 5];

    println!("{}", a[0]);
}
