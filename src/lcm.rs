pub fn owership() {


    let v=vec![1,2,3,4,5];
/*
    let v2=v;

    let foo = |v:Vec<i32>| {
        println!("v: {:?}",v);
    };
    
    println!("v: {:?}",v); 
    println!("v2: {:?}",v2);
    // This line will cause a compile-time error because `v` has been moved to `v2` and cannot be used anymore. Main resaon is that the ownership of the vector `v` has been transferred to `v2`, and after that point, `v` is no longer valid. In Rust, when you assign a value to another variable, the ownership of that value is moved to the new variable, and the original variable can no longer be used. This is a fundamental concept in Rust's ownership system, which helps prevent data races and ensures memory safety.
*/
    

/*
    let mut a=3;
    let mut b=a;
    println!("a: {}",a);
    a = 10; 
    println!("b: {}",b);
    println!("a: {}",a);
    
    
    let mut c=Box::new(3);
    let mut d=c;
    //    println!("c: {}",c);
    println!("d: {}",d);
    //    println!("c: {}",c);
 */

    let print_vector = |x:Vec<i32>| -> Vec<i32> {
        println!("x: {:?}",x);
        x
    };
    let vv=print_vector(v);
    println!("vv: {}",vv[0]);
    println!("v: {:?}",v[0]); // Heap te olan bir değişken veri tipleri için ownership transferi gerçekleşir. Bu nedenle v değişkeni artık geçerli değildir ve kullanılamaz. Bu, Rust'ın sahiplik sistemi sayesinde bellek güvenliğini sağlar.

    // Ama değer tipi eğer stack te ise ownership transferi gerçekleşmez. Bu nedenle v değişkeni hala geçerlidir ve kullanılabilir.

}