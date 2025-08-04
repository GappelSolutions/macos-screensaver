use std::io; 

pub fn run_user_input_examples() {
    println!("\n--- User Input Examples ---");

    // -------------------------------------------------------------------------
    // 1. Reading a line of text (blocking, waits for Enter)
    // -------------------------------------------------------------------------
    println!("\n### 1. Reading a Line ###");
    println!("Please enter your name:");

    // Create a mutable String to store the input
    let mut name = String::new(); // String is growable, needed for user input

    // `io::stdin()` gets a handle to the standard input stream.
    // `.read_line(&mut name)` reads a line from stdin into the `name` String.
    // It returns a `Result<usize, io::Error>`.
    // `.expect(...)` is used here for simplicity in example, but in real apps
    // you would match on the `Result` to handle errors.
    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read line");

    // `name` will include the newline character at the end.
    // `.trim()` removes leading/trailing whitespace, including newlines.
    let name = name.trim();
    println!("Hello, {}!", name);


    // -------------------------------------------------------------------------
    // 2. Reading and Parsing Numeric Input
    // -------------------------------------------------------------------------
    println!("\n### 2. Reading and Parsing ###");
    println!("Please enter your age:");

    let mut age_input = String::new();
    io::stdin()
        .read_line(&mut age_input)
        .expect("Failed to read age");

    // `.trim()` removes whitespace.
    // `.parse::<u32>()` attempts to convert the string to an unsigned 32-bit integer.
    // It returns a `Result<u32, ParseIntError>`.
    // We use a `match` to handle potential parsing errors gracefully.
    let age: u32 = match age_input.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Invalid age entered. Using default of 0.");
            0
        }
    };
    println!("You are {} years old.", age);


    // -------------------------------------------------------------------------
    // 3. Reading Single Key Presses (Requires an External Crate)
    // -------------------------------------------------------------------------
    // The standard library's `io::stdin().read_line()` is for line-buffered input,
    // meaning input is only sent to your program after the user presses Enter.
    // For single key presses (e.g., arrow keys, 'q' without Enter),
    // you need to put the terminal into "raw mode" and listen for individual events.
    // This is platform-specific and not provided by Rust's standard library.
    // The `crossterm` crate, which we added, can handle this!
    // We'll demonstrate it in the terminal rendering section.
    // For now, understand that `std::io` is for line-based text input.
    println!("\n### 3. Single Key Presses (See Terminal Rendering) ###");
    println!("(More advanced key input demonstrated in next section using `crossterm`)");
}
