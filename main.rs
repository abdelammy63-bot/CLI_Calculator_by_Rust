fuse std::io;
// owner yassin.al.amrouss and i am going to use ur code
fn main(){

let mut num1 = String::new();println!("Enter your number sfir:");
io::stdin().read_line(&mut num1).unwrap();
let num1: f64 = num1.trim().parse().unwrap();

let mut op = String::new();println!("Enter your operator:");
io::stdin().read_line(&mut op).unwrap();
let op = op.trim();
println!("Enter your last number sir:");
let mut num2= String::new();
io::stdin().read_line(&mut num2).unwrap();
let num2: f64 = num2.trim().parse().unwrap();

if op == "+" {
    println!("   >> {} + {} = {} ",num1,num2,num1+num2);
} else if op == "-" {
    println!("   >> {} - {} = {} ",num1,num2,num1-num2);
} else if op == "*" {
    println!("   >> {} x {} = {} ",num1,num2,num1*num2);
} else if op == "/" {
    if num2 != 0.0 {
     println!("   >> {} / {} = {} ",num1,num2,num1/num2);
    }
    else {
        loop{
            println!("EROOOORRRR!")
        }
    }
} else {
        println!("sorry but you put something wrong!")
    }
}
