/// This function demonstrates the core concepts of Ownership, Borrowing, and Lifetimes.
pub fn run_ownership_examples() {
    println!("\n--- Ownership Examples ---");

    // -------------------------------------------------------------------------
    // 1. OWNERSHIP RULES
    // -------------------------------------------------------------------------
    println!("\n### 1. Ownership Rules ###");

    // Rule 1: Each value in Rust has a variable that's called its owner.
    let s1 = String::from("hello"); // s1 now owns the String data on the heap
    println!("s1: {}", s1);

    // Rule 2: There can only be one owner at a time.
    // When you assign one variable to another, ownership is "moved" (not copied for heap data).
    let s2 = s1; // s1's ownership of "hello" is moved to s2.
                // s1 is now invalid and cannot be used.
    println!("s2: {}", s2);
    // println!("s1: {}", s1); // COMPILE-TIME ERROR: value borrowed here after move

    // This is different for primitive types (like integers) because they implement `Copy` trait.
    // These are stored on the stack and are cheap to copy.
    let x = 5; // x owns the integer 5
    let y = x; // The value 5 is copied, y gets a new copy. x is still valid.
    println!("x: {}, y: {}", x, y);

    // Rule 3: When the owner goes out of scope, the value will be dropped.
    // Rust automatically calls the `drop` function for you.
    { // New scope created by curly braces
        let _s3 = String::from("scoped string");
        println!("_s3 is in scope: {}", _s3);
        // _s3 goes out of scope here, and "scoped string" is automatically freed.
    }
    // println!("_s3: {}", _s3); // COMPILE-TIME ERROR: cannot find value `_s3` in this scope


    // -------------------------------------------------------------------------
    // 2. BORROWING (REFERENCES)
    // -------------------------------------------------------------------------
    // To allow multiple parts of your code to access data without transferring ownership,
    // you use references, a process called "borrowing."
    println!("\n### 2. Borrowing (References) ###");

    let s4 = String::from("original string");
    // `&` creates an immutable reference (a "borrow")
    // The reference points to `s4`'s data, but does not take ownership.
    let len = calculate_length(&s4);
    println!("The length of '{}' is {}.", s4, len); // s4 is still valid here!

    // The reference `&str` in `calculate_length` function has a lifetime.
    // This ensures it doesn't outlive the data it refers to.

    // -------------------------------------------------------------------------
    // 3. MUTABLE REFERENCES
    // -------------------------------------------------------------------------
    println!("\n### 3. Mutable References ###");

    let mut s5 = String::from("hello"); // Must declare `s5` as mutable (`mut`)
    change_string(&mut s5); // `&mut` creates a mutable reference
    println!("Modified string: {}", s5);


    // -------------------------------------------------------------------------
    // 4. THE GOLDEN RULE OF REFERENCES
    // -------------------------------------------------------------------------
    // At any given time, you can have EITHER one mutable reference
    // OR any number of immutable references, but NOT BOTH simultaneously.
    // This rule is enforced at COMPILE TIME by the Borrow Checker.

    println!("\n### 4. The Golden Rule of References ###");
    let mut s6 = String::from("golden rule string");

    // Scenario A: Multiple immutable references (OK)
    let r1 = &s6; // first immutable borrow
    let r2 = &s6; // second immutable borrow
    println!("r1: {}, r2: {}", r1, r2); // Usage of immutable references
    // After these lines, r1 and r2 are no longer in scope (or are no longer used),
    // allowing other types of borrows if they were.

    // Scenario B: One mutable reference and NO other references (OK)
    let r3 = &mut s6; // A single mutable borrow is fine
    // println!("r1: {}", r1); // COMPILE-TIME ERROR: cannot borrow `s6` as mutable more than once
    // println!("r2: {}", r2); // COMPILE-TIME ERROR: cannot borrow `s6` as mutable because it is also borrowed as immutable
    println!("r3 (modified by ref): {}", r3);
    r3.push_str("... modified!"); // Can modify data through mutable reference
    println!("s6 (after r3 modification): {}", s6);

    // After r3 is used and goes out of scope (or its last use), we can create new references.
    // Rust's borrow checker is smart and knows when a reference is no longer used.
    let r4 = &s6; // New immutable reference after `r3` is no longer active.
    println!("r4: {}", r4);


    // Scenario C: Trying to have a mutable and an immutable reference simultaneously (ERROR)
    // The following lines would cause a compile-time error if uncommented:
    /*
    let mut s7 = String::from("bad scenario");
    let r_imm = &s7;       // First, an immutable reference
    let r_mut = &mut s7;   // Then, try to create a mutable reference
                           // COMPILE-TIME ERROR! `s7` is already borrowed as immutable
    println!("r_imm: {}, r_mut: {}", r_imm, r_mut);
    */

    // Scenario D: Trying to have two mutable references simultaneously (ERROR)
    /*
    let mut s8 = String::from("another bad scenario");
    let mr1 = &mut s8;
    let mr2 = &mut s8; // COMPILE-TIME ERROR! `s8` is already borrowed as mutable
    mr1.push_str("!");
    mr2.push_str("?");
    */

    // -------------------------------------------------------------------------
    // 5. LIFETIMES (Brief Introduction)
    // -------------------------------------------------------------------------
    // Lifetimes are a compile-time concept that ensure references are always valid.
    // They prevent "dangling pointers" and "use-after-free" errors.
    // You rarely write explicit lifetime annotations for simple cases.
    println!("\n### 5. Lifetimes (Brief Intro) ###");

    // Example where Rust implicitly handles lifetimes (most common case)
    let string1 = String::from("abcd");
    let string2 = "xyz"; // &str string slice
    let longest_str = get_longest(&string1, string2); // Lifetime of return is tied to shorter input
    println!("The longest string is '{}'.", longest_str);

    // If string2 lived for a shorter time than string1, and the result was
    // based on string2, then `longest_str` would not be able to outlive string2.
}

// Function that takes an immutable reference
// It "borrows" the String, but doesn't take ownership.
fn calculate_length(s: &String) -> usize { // `&String` is an immutable reference to a String
    s.len() // `.len()` method returns the length of the string as a `usize`
} // `s` goes out of scope here, but since it didn't own the data, nothing is freed.

// Function that takes a mutable reference
fn change_string(some_string: &mut String) { // `&mut String` is a mutable reference
    some_string.push_str(", world!"); // Can modify the String through the mutable reference
} // `some_string` goes out of scope, but again, nothing is freed.

// Function with explicit lifetime annotation (example to illustrate, don't overthink for now)
// `&'a str` means "a string slice that lives for at least as long as lifetime 'a"
// The function signature indicates that the returned `&str` will live for
// the *shortest* of the two input lifetimes.
fn get_longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}
