mod arithmetic;
mod compress_keys;
mod serialization;

use compress_keys::compressing_ciphertests;
use arithmetic::arithmetic_operations;
use serialization::data_serialization;

fn main() {
    arithmetic_operations();
    compressing_ciphertests();
    data_serialization();
}