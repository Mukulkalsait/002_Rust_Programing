pub fn refr_de_refer_1() {
    println!("Simple References");
    let age = 29;
    let ref_age = &age;
    let actual_age = *ref_age;
    println!("age: {}, ref_age: {}, actual_age: {}", age, ref_age, actual_age);
}

pub fn refr_de_refer_2() {
    println!("Mutable References.");
    let mut age = 29;
    let ref_age = &mut age; // Y: 1.
    *ref_age = 30;
    let actual_age = *ref_age;
    println!("age: {}, ref_age: {}, actual_age: {}", age, ref_age, actual_age);

    // Y: HERE :
    //  in 1. => we have mutable borrow. -> RUST SAYS
    //  we are trying to access 'age' while 'ref_age' still holds &MUT => OVERLAPING ACCESS.

    println!("age: {}", age);
}

pub fn refr_de_refer_3() {
    println!("Mutable References as string.");
    let mut age = String::from("value");
    let ref_age = &mut age;
    let actual_age = *ref_age;
    println!("age: {}, ref_age: {}, actual_age: {}", age, ref_age, actual_age);
}

pub fn refr_de_refer_4() {
    let mut x = String::from("Hello");
    let r = &mut x;
    let y = &*r;
    println!("y : {}", y);
    println!("r : {}", r);
    println!("x : {}", x);
    println!(" We can print r & y together but not x with any one of them.");
}

pub fn refr_de_refer_5() {
    let mut x = String::from("Hello");
    let r = &mut x;
    let y = *r;
    println!("y : {}", y);
    println!("r : {}", r);
    println!("x : {}", x);
    println!(" We can Still print r & y together but not x with any one of them.");
}
