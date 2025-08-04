// This is a documentation comment. It supports Markdown and is used by `rustdoc`.
// Use `cargo doc --open` to generate and view documentation.
/// This function serves as the main entry point for function examples.
/// It calls various other functions to demonstrate their usage.
pub fn run_functions_examples() {
    println!("\n--- Functions Examples ---");

    // Calling a simple function
    say_hello();

    // Calling a function with parameters
    greet_person("Alice"); // String literal (&str)
    greet_person("Bob");

    // Calling a function with multiple parameters
    print_sum(10, 20);

    // Calling a function that returns a value
    let five = get_five();
    println!("The value of five is: {}", five);

    let sum = add_numbers(25, 17);
    println!("The sum of 25 and 17 is: {}", sum);

    let minus_one = subtract_numbers(5, 6);
    println!("5 minus 6 is: {}", minus_one);

    // Example of a function returning a unit type implicitly
    let result_unit = function_returning_unit();
    println!("Result of function_returning_unit: {:?}", result_unit); // Prints: Result of function_returning_unit: ()

    // Using an expression for return
    let twelve = create_number_from_expression();
    println!("Number created from expression: {}", twelve);
}

// Function definition: `fn` keyword, name, parentheses for parameters, curly braces for body
// Functions don't implicitly return anything unless specified
fn say_hello() {
    println!("Hello from a simple function!");
}

// Function with a single parameter
// Parameters MUST have explicit type annotations in Rust
fn greet_person(name: &str) { // `name` is a parameter of type `&str` (string slice)
    println!("Greetings, {}!", name);
}

// Function with multiple parameters
// Each parameter needs its own name and type
fn print_sum(a: i32, b: i32) { // `a` and `b` are parameters of type `i32`
    println!("The sum is: {}", a + b);
}

// Function returning a value
// The `->` syntax specifies the return type
fn get_five() -> i32 { // This function returns an `i32`
    5 // This is an expression. The last expression in a function is its return value.
      // Note: No semicolon here! If there were, it would be a statement, and the function
      // would implicitly return `()`, causing a compile error because `i32` was expected.
}

// Function with parameters and a return value
fn add_numbers(num1: i32, num2: i32) -> i32 {
    num1 + num2 // This is an expression. Its value is returned.
}

// Example demonstrating explicit `return` keyword (less common for last expression)
fn subtract_numbers(num1: i32, num2: i32) -> i32 {
    return num1 - num2; // Using `return` keyword with a semicolon makes it a statement.
                        // Can be used to return early from a function.
}

// Function implicitly returning the unit type `()`
// This is the default return type if no `-> Type` is specified, or if the
// last line is a statement (ends with a semicolon).
fn function_returning_unit() {
    // This function body ends with a statement
    // The `println!` macro returns `()`, so the function implicitly returns `()`
    println!("This function returns nothing explicitly (i.e., returns unit `()`)");
}

// Example of a function returning the result of an expression block
fn create_number_from_expression() -> i32 {
    let y = {
        let x = 3;
        x + 1 // This is an expression, its value is 4
    }; // The value of this block, 4, is bound to `y`

    // The entire 'if' is an expression that evaluates to 8
    let z = if y == 4 { 8 } else { 0 };

    // The last expression in the function body is returned.
    // The previous lines (let y = ..., let z = ...) were statements (ended with ;)
    y + z // This is the last expression. 4 + 8 = 12.
}
