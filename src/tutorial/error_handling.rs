// Include necessary standard library traits for error handling
// `Error` trait allows our custom errors to be treated generically
use std::error::Error;
// `fs` module for file system operations
use std::fs::File;
// `io` module for input/output operations and their errors
use std::io::{self, Read, Write};

pub fn run_error_handling_examples() {
    println!("\n--- Error Handling Examples ---");

    // -------------------------------------------------------------------------
    // 1. `panic!` - For Unrecoverable Errors
    // -------------------------------------------------------------------------
    println!("\n### 1. `panic!` ###");
    // `panic!` causes your program to crash immediately.
    // Use it for unrecoverable errors, logical bugs, or when invariants are violated.
    // Example (commented out to prevent actual crash):
    // panic!("Crash and burn! This is an unrecoverable error.");

    // Accessing out of bounds on an array (common source of panic in debug mode)
    let v = vec![1, 2, 3];
    // This will panic at runtime if uncommented and index is out of bounds
    // let fourth = v[3]; // Index 3 is out of bounds for a vector of length 3
    // println!("Fourth element: {}", fourth);

    // -------------------------------------------------------------------------
    // 2. `Option<T>` - For Possible Absence of a Value (Similar to nullable types)
    // -------------------------------------------------------------------------
    // `Option<T>` is an enum with two variants:
    // `Some(T)`: A value is present.
    // `None`: No value is present.
    println!("\n### 2. `Option<T>` ###");

    fn get_first_char(s: &str) -> Option<char> {
        s.chars().next() // `next()` method on iterator returns `Option<char>`
    }

    let first = get_first_char("hello");
    let empty_str_char = get_first_char("");

    // Handling `Option` using `match`
    match first {
        Some(c) => println!("First char of 'hello': {}", c),
        None => println!("String 'hello' has no first character."),
    }

    match empty_str_char {
        Some(c) => println!("First char of '': {}", c),
        None => println!("String '' has no first character."),
    }

    // Unwrapping `Option` (DANGEROUS if `None` is possible)
    // `unwrap()`: Returns the value inside `Some`, panics if `None`.
    // `expect("message")`: Like `unwrap()`, but lets you provide a custom panic message.
    let unwrapped_char = get_first_char("rust").unwrap();
    println!("Unwrapped first char of 'rust': {}", unwrapped_char);
    // let panicking_unwrap = get_first_char("").unwrap(); // This would panic!
    // let panicking_expect = get_first_char("").expect("Should have a character!"); // This would panic!

    // Using `if let` with `Option` (common and concise)
    if let Some(c) = get_first_char("world") {
        println!("Using `if let`: First char of 'world': {}", c);
    } else {
        println!("Using `if let`: 'world' had no first char (shouldn't happen here).");
    }


    // -------------------------------------------------------------------------
    // 3. `Result<T, E>` - For Recoverable Errors
    // -------------------------------------------------------------------------
    // `Result<T, E>` is an enum with two variants:
    // `Ok(T)`: Operation succeeded, and a value of type `T` is returned.
    // `Err(E)`: Operation failed, and an error of type `E` is returned.
    println!("\n### 3. `Result<T, E>` ###");

    fn divide(numerator: f64, denominator: f64) -> Result<f64, String> {
        if denominator == 0.0 {
            Err(String::from("Cannot divide by zero"))
        } else {
            Ok(numerator / denominator)
        }
    }

    let div_result1 = divide(10.0, 2.0);
    let div_result2 = divide(10.0, 0.0);

    // Handling `Result` using `match` (most explicit way)
    match div_result1 {
        Ok(value) => println!("10.0 / 2.0 = {}", value),
        Err(error) => println!("Error dividing: {}", error),
    }

    match div_result2 {
        Ok(value) => println!("10.0 / 0.0 = {}", value),
        Err(error) => println!("Error dividing: {}", error),
    }

    // Unwrapping `Result` (DANGEROUS if `Err` is possible)
    // `unwrap()` and `expect()` also exist for `Result`, with the same panic behavior.
    let successful_div = divide(15.0, 3.0).unwrap();
    println!("Successful division (unwrapped): {}", successful_div);
    // let failing_div = divide(10.0, 0.0).unwrap(); // This would panic!

    // Using `if let` with `Result` (for quick success/failure check)
    if let Ok(value) = divide(100.0, 10.0) {
        println!("Division result via `if let`: {}", value);
    } else {
        println!("Division failed via `if let`.");
    }


    // -------------------------------------------------------------------------
    // 4. Propagating Errors with the `?` Operator
    // -------------------------------------------------------------------------
    // The `?` operator is a concise way to propagate (return) an `Err` value
    // from a function if an operation fails. If the operation succeeds (`Ok`),
    // the value inside `Ok` is extracted and used.
    // `?` can only be used in functions that return `Result` (or `Option`).
    println!("\n### 4. `?` Operator ###");

    // This function will read a file into a String
    fn read_username_from_file() -> Result<String, io::Error> {
        // `File::open` returns `Result<File, io::Error>`
        // If it's `Ok`, `f` gets the `File`. If `Err`, `?` immediately returns `Err`.
        let mut f = File::open("hello.txt")?; // Note: `io::Error` is the error type

        let mut s = String::new();
        // `f.read_to_string` returns `Result<usize, io::Error>`
        f.read_to_string(&mut s)?; // Again, `?` propagates error if read fails

        Ok(s) // If both succeed, return `Ok(String)`
    }

    // Simpler, more idiomatic version using `fs::read_to_string`
    fn read_username_from_file_idiomatic() -> Result<String, io::Error> {
        std::fs::read_to_string("hello.txt") // Returns Result<String, io::Error> directly
    }


    // Let's create a dummy file for demonstration
    // If you don't have a `hello.txt`, this will demonstrate the error case.
    // If it exists, it will demonstrate the success case.
    println!("\nAttempting to read hello.txt...");
    match File::create("hello.txt") {
        Ok(mut file) => {
            if let Err(e) = file.write_all(b"myusername").map_err(|e| io::Error::new(e.kind(), e.to_string())) {
                eprintln!("Failed to write to file: {}", e);
            }
        },
        Err(e) => eprintln!("Failed to create hello.txt: {}", e),
    }

    // Call the function that uses `?`
    match read_username_from_file() {
        Ok(username) => println!("Username read from file: {}", username),
        Err(e) => {
            // Error type is `std::io::Error`
            println!("Error reading username from file: {:?}", e);
            // You can inspect the error kind
            if e.kind() == io::ErrorKind::NotFound {
                println!("File not found. Make sure hello.txt exists.");
            }
        },
    }

    match read_username_from_file_idiomatic() {
        Ok(username) => println!("Username (idiomatic) read from file: {}", username),
        Err(e) => println!("Error reading username (idiomatic) from file: {:?}", e),
    }


    // -------------------------------------------------------------------------
    // 5. Custom Error Types (Brief Example)
    // -------------------------------------------------------------------------
    // For more complex applications, you often define your own custom error types
    // using enums.
    println!("\n### 5. Custom Error Types ###");

    #[derive(Debug)]
    enum MyCustomError {
        ParseError(String),
        NetworkError(String),
        DatabaseError(String),
    }

    // Implement the `Display` trait for user-friendly messages
    impl std::fmt::Display for MyCustomError {
        fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            match self {
                MyCustomError::ParseError(msg) => write!(f, "Parsing failed: {}", msg),
                MyCustomError::NetworkError(msg) => write!(f, "Network issue: {}", msg),
                MyCustomError::DatabaseError(msg) => write!(f, "DB operation failed: {}", msg),
            }
        }
    }

    // Implement the `Error` trait to allow `?` propagation from other `Error` types
    // and to enable generic error handling.
    impl Error for MyCustomError {}

    fn simulate_operation(input: &str) -> Result<i32, MyCustomError> {
        if input.contains("fail_parse") {
            Err(MyCustomError::ParseError(String::from("Invalid number format")))
        } else if input.contains("fail_net") {
            Err(MyCustomError::NetworkError(String::from("Connection dropped")))
        } else if input.contains("fail_db") {
            Err(MyCustomError::DatabaseError(String::from("Table not found")))
        } else {
            Ok(input.len() as i32) // Simulate a successful operation
        }
    }

    match simulate_operation("success") {
        Ok(len) => println!("Operation success, len: {}", len),
        Err(e) => println!("Operation failed: {}", e), // Uses Display trait
    }

    match simulate_operation("fail_net") {
        Ok(len) => println!("Operation success, len: {}", len),
        Err(e) => println!("Operation failed: {}", e),
    }
}
