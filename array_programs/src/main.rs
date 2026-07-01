fn main() {
    // Array
    // let arr1:[u8;5];  // array decalaration
    // let mut arr1;
    // arr1 = [1,2,3,4,5];

    // println!("arr1[0]={}",arr1[0]);
    // println!("arr1 = {:?}", arr1);

    // arr1[2] = 30;
    // println!("arr1={:?}", arr1);

    // println!("Array Length is {}", arr1.len());

    let mut arr = ["Hello", "world","Coders"];
    write_arr(&mut arr);
    println!("arr={:?}", arr);
}

fn write_arr(arr2:&mut [&str;3]){   // pass reference of arr arr are not copy
    arr2[0] = "Fellow";
    println!("arr1={:?}",arr2);
}

// fn write_arr(mut arr1:[&str;3]){ // arr1 new copy of arr
//     arr1[0] = "Fellow";
//     println!("arr1={:?}",arr1);
// }
