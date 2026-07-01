fn main() {
    // let mut v:Vec<i32> = Vec::new();   // option 1
    // let mut v = Vec::<i32>::new(); // option 2

    // v.push(1);
    // v.push(2);
    // v.push(3);
    // let mut v = vec![1,2,3,4,5]; // initailization
    // v.push(10);
    // v.pop();
    // println!("Vector={:?}", v)

    let mut vrr: Vec<&str> = vec!["Hello","World","Coders"];
    write_vrr(&mut vrr);  // if you don't want to pass reference so you can pass .clone()
    println!("Vector={:?}",vrr);
}
fn write_vrr(vrr2:&mut Vec<&str>){
    vrr2.push("Eaters");
    println!("vrr2={:?}",vrr2);
}

