use std::env; // Bring the `env` module into scope for environment-related functions

pub fn run_command_args_examples() {
    println!("\n--- Command Line Arguments Examples ---");

    // `env::args()` returns an iterator over the command-line arguments.
    // The first argument (index 0) is typically the path to the executable itself.
    let args: Vec<String> = env::args().collect(); // Collects iterator into a Vec<String>

    println!("All command-line arguments: {:?}", args);
    println!("Number of arguments: {}", args.len());

    // Basic check for arguments
    if args.len() > 1 {
        println!("The first custom argument is: {}", args[1]);

        // You can iterate over them:
        println!("All arguments (iterated):");
        for (i, arg) in args.iter().enumerate() {
            println!("  Argument {}: {}", i, arg);
        }

        // Example: simple parsing
        if args.len() > 2 {
            let num_str = &args[2];
            match num_str.parse::<i32>() {
                Ok(num) => println!("Parsed second argument as a number: {}", num),
                Err(_) => println!("Second argument '{}' is not a valid number.", num_str),
            }
        }
    } else {
        println!("No additional command-line arguments provided.");
        println!("Try running: `cargo run -- example_arg 123`");
        println!("Note: `cargo run --` passes arguments to YOUR program.");
    }
}
