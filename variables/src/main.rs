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

}
