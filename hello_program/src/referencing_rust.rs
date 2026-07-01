pub fn example_referencing(){
    let x = 5;
     println!("address = {:p}",&x);
    let y = &x;
    println!("address = {:p}",y);

}