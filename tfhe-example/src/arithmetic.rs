use tfhe::{ConfigBuilder, generate_keys, set_server_key, FheUint8};
use tfhe::prelude::*;

pub fn arithmetic_operations() {
    let config = ConfigBuilder::default().build();

    // Client-side
    let (client_key, server_key) = generate_keys(config);

    let clear_a:u8 = 27;
    let clear_b:u8 = 3;

    let a = FheUint8::encrypt(clear_a, &client_key);
    let b = FheUint8::encrypt(clear_b, &client_key);

    //Server-side
    set_server_key(server_key);
    let addition = &a + &b;
    let multiplication = &a * &b;
    let subtraction = &a - &b;
    let bit_and = &a & &b;

    //Client-side
    let decrypted_addition: u8 = addition.decrypt(&client_key);
    let decrypted_multiplication: u8 = multiplication.decrypt(&client_key);
    let decrypted_subtraction: u8 = subtraction.decrypt(&client_key);
    let decrypted_bit_and: u8 = bit_and.decrypt(&client_key);

    let clear_addition = clear_a + clear_b;
    let clear_multiplication = clear_a * clear_b;
    let clear_subtraction = clear_a - clear_b;
    let clear_bit_and = clear_a & clear_b;

    assert_eq!(decrypted_addition, clear_addition);
    assert_eq!(decrypted_multiplication, clear_multiplication);
    assert_eq!(decrypted_subtraction, clear_subtraction);
    assert_eq!(decrypted_bit_and, clear_bit_and);
    println!("Decrypted addition: {} and Clear addition: {}", decrypted_addition, clear_addition);
    println!("Decrypted multiplication: {} and Clear multiplication: {}", decrypted_multiplication, clear_multiplication);
    println!("Decrypted subtraction: {} and Clear subtraction: {}", decrypted_subtraction, clear_subtraction);
    println!("Decrypted bit and: {} and Clear bit and: {}", decrypted_bit_and, clear_bit_and);
}