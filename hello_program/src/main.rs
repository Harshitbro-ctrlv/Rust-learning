mod owership;
mod mutable_reference;
mod referencing_rust;
mod dangling_referencing;
fn main() {
    // &str fixed length string
    // let string_literal:&str = "HI, code";
    // println!("This is string literal {string_literal}");

    // String dynamic length string
    // let mut  string_literal1 =String::from( "HI, code");
    // string_literal1.push_str(" What's up");
    // println!("This is string literal {string_literal1}");

    // Tuple
    // let emp_info: (&str, u8) = ("Harshit", 21);
    // let emp_name = emp_info.0;
    // let emp_age = emp_info.1;

    // destructuring
    // let (employee_name, employee_age) = emp_info;

    // println!("Employee Name={employee_name}, Employee Age ={employee_age}");
    // println!("Employee Name={emp_name}, Employee Age ={emp_age}");

    // functions
    // print_value(5);
    // let num1: u8 = 10;
    // let num2: u8 = 20;
    // let result: u8 = add(num1, num2);
    // println!("The sum of num1 and num2: {result}");

    // ownership
    // let a = 5; // stack allocation
    // let b = a;
    // println!("a={a}");
    // println!("b={b}");

    // start of ownership
    // let str1 = String::from("Hello"); // str1 is the owner of hello
    // let str2 = str1; // transfer if ownership str2 is the new owner of hello
    // println!("str1={str1}");
    // println!("str2={str2}");

    // ownership & Function
    // reference example
    let x = String::from("Hello");
    process_string(&x); // if you don't use & so you move the ownership '&' symobol are reference operator and this opration is called borrow operation
    println!("The value of x in process_string() is {x}");
    // tuple and clone example | clone is expensive mothod for memory
    let s1 = String::from("Hello");
    // let (s2, len) = owership::calculate_length(s1);
    let len = owership::calculate_length(s1.clone());
    println!("The length of {s1} is {len}");

    // mutable reference example
    mutable_reference::mutable_reference();

    // referencing examples in rust
    referencing_rust::example_referencing();

    // dangling reference
    // let refernece = dangling_referencing::create_string_ref();
    // println!("{refernece}");
}

fn process_string(item: &String) {
    println!("The value of x in process_string() is {item}");
}

// fn print_value(item: u8) {
//     println!("Hello world {item}");
// }
// fn add(item1: u8, item2: u8) -> u8 {
//     return item1 + item2;
// }
