pub fn mutable_reference(){
    let mut s1 = String::from("Hello");
    let str1 = append_string(& mut s1);
    println!("The new String is {str1}");
}
fn append_string(s3:&mut String)-> &mut String{
    s3.push_str("World");
    return s3;
}
// because by default the reference operation are immutable  