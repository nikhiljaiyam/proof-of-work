fn main() {
    println!("Hello, world!");
    another_function();
    parametrized_fn(5);
    print_with_units(55,'m');
    let x = five();
    println!("Function five() returns {x}");
}

fn another_function(){
    println!("another funcion");
}

fn parametrized_fn(x:i32){
    println!("The value of x is {x}");
}

fn print_with_units(value: i32, units: char){
    println!("Value is  : {value} {units}");
}

fn five() -> i32 {
    5
}