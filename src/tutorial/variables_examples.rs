// `pub` makes this function publicly visible outside this module.
pub fn run_variable_examples() {
    // 1. Immutable variable (default)
    let greeting = "Hello";
    println!("{} Rustaceans!", greeting);

    // 2. Mutable variable
    let mut message = "Goodbye";
    println!("{}", message);

    message = "Farewell";
    println!("{}", message);

    // 3. Shadowing
    let x = 5;
    let x = x + 1;
    let x = x * 2;
    println!("The value of x is: {}", x);

    let spaces = "   ";
    let spaces = spaces.len();
    println!("Spaces count: {}", spaces);
}

// You can add other functions or data structures here that are related
pub fn another_example(name: &str) {
    println!("Hello from another example, {}!", name);
}
