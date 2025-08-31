mod algorithms;

fn main(){
    let content = "This is Bitcoin Hash";
    let hashed_content = algorithms::root_hash::root_hash(content);
    println!("The hashed text is {}",hashed_content);
}