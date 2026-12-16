
fn main () {
    // Variables :-
    println!("Variables :-");
    immutable_variables();
    mutable_variables();
    constant_variables();
    shadowing_variables();
    shd_ex();

    // Data Types :-
}

// Immutable Variables :-
fn immutable_variables(){
    println!("Immutable Variables :-");
    let a = 10;
    println!("The value of a is {a}");
}

//Mutable variables:-
fn mutable_variables(){
    println!("Mutable Variables :-");
    let mut b = 40;
    println!("The initial mutable value is {b}");
    b = 33;
    println!("The value was changed from 40 to {b}");
}

// Constant Variables :-
fn constant_variables(){
    println!("Constant Variables :-");
    const TOTAL_HOURS: u32 = 24;
    println!("The total hours per day is {TOTAL_HOURS}");
}

// Shadowing :-
fn shadowing_variables(){
    println!("Shadowing Variable");
    let shd_one = "Hi";
    println!("Before Shadowing -> {shd_one}");
    let shd_one = "Bye";
    println!("After Shadowing -> {shd_one}");
}

// Example for Shadowing :-
fn shd_ex(){
    let x = 10;
    let x = x + 1;
    {
        let x = x * 2;
        println!("The value of inner x is {x}");
    }
    println!("The value of outer x is {x}");
}

// Data Types :-