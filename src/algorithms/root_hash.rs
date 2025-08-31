pub fn root_hash(input : &str)->u64{
    let mut hash : u64 = 0;
    for byte in input.bytes(){
        hash=hash.wrapping_mul(31).wrapping_add(byte as u64);
    }
    hash
}