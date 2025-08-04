pub fn run_control_flow_examples() {
    println!("\n--- If/Else Expressions ---");
    let number = 7;

    // 1. `if`/`else if`/`else`
    // Condition must be a `bool` (unlike C where non-zero is true)
    if number < 5 {
        println!("Condition was true");
    } else if number % 2 == 0 { // Check if number is even
        println!("Number is even");
    } else {
        println!("Condition was false (number is odd)");
    }

    // `if` is an expression: it returns a value!
    let condition = true;
    let result = if condition {
        5 // This is the value returned if condition is true
    } else {
        6 // This is the value returned if condition is false
    }; // Note: no semicolon after 5 or 6, but after the whole `if` expression

    println!("The value of result is: {}", result);

    // Both branches of an `if` expression must return the same type.
    // let result_error = if condition { 5 } else { "six" }; // COMPILE-TIME ERROR!

    println!("\n--- Loop Expressions ---");
    // 2. `loop`
    // `loop` creates an infinite loop. You must explicitly break out of it.
    let mut counter = 0;
    let result_from_loop = loop {
        counter += 1;
        println!("Loop iteration: {}", counter);

        if counter >= 10 {
            // `break` exits the loop.
            // We can also return a value from the loop using `break <value>;`
            break counter * 2;
        }
    }; // Semicolon because the loop is an expression and its value is bound to `result_from_loop`

    println!("Result from loop: {}", result_from_loop);

    // You can use loop labels for nested loops
    'outer_loop: loop {
        println!("Entered outer loop");
        'inner_loop: loop {
            if false {
                break 'inner_loop;
            }

            println!("Entered inner loop");
            break 'outer_loop; // Breaks out of the labeled 'outer_loop'
        }
        // This code is not reached because 'inner_loop' breaks 'outer_loop'
        // println!("This won't print");
    }
    println!("Exited outer loop using label");


    println!("\n--- While Loops ---");
    // 3. `while` loop
    // Runs as long as a condition is true.
    let mut num = 3;
    while num != 0 {
        println!("{}!", num);
        num -= 1;
    }
    println!("LIFTOFF!!!");


    println!("\n--- For Loops ---");
    // 4. `for` loop (most common and idiomatic in Rust)
    // Used to iterate over anything that implements the `IntoIterator` trait.

    // Iterating over a range (inclusive start, exclusive end)
    for i in 1..5 { // Range from 1 up to (but not including) 5
        println!("Range number: {}", i);
    }

    // Iterating over a range (inclusive start, inclusive end)
    for i in 1..=5 { // Range from 1 up to and including 5
        println!("Inclusive range number: {}", i);
    }

    // Iterating over an array (or vector)
    let a = [10, 20, 30, 40, 50];
    for element in a.iter() { // `.iter()` creates an iterator over the elements
        println!("Array element: {}", element);
    }

    // Iterating with index (using `.enumerate()`)
    for (index, element) in a.iter().enumerate() {
        println!("Element at index {}: {}", index, element);
    }

    // Iterating over characters in a string (more complex, but common)
    let s = "Rustaceans";
    for c in s.chars() {
        println!("Character: {}", c);
    }


    println!("\n--- Match Expression (Brief Intro) ---");
    // 5. `match` expression (Rust's powerful pattern matching)
    // Similar to a `switch` statement in C, but much more powerful.
    // Must be exhaustive (cover all possibilities).
    let finger = 3;
    let finger_name = match finger {
        1 => "Thumb",
        2 => "Index",
        3 => "Middle",
        4 => "Ring",
        5 => "Pinky",
        _ => "Invalid Finger Number", // The underscore `_` is a wildcard, catches all other cases
    }; // `match` is also an expression, so it ends with a semicolon here

    println!("Finger number {} is the {}", finger, finger_name);
}
