fn main() {
    fn is_even(num:u8)->bool{
        return num%2 ==0;
    }
    let number = 5;
    match number {
        x if is_even(x)=>println!("Even"),
        x if !is_even(x)=>println!("Odd"),
        _=>println!("Zero"),
    }
}
