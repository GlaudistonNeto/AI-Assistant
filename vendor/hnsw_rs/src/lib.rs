//#![feature(portable_simd)]
// prededing line to uncomment to get std::simd by using
// packed_simd_2 = { version = "0.3", optional = true}
// and compile with cargo [test|build] --features "stdsimd" ...

// for logging (debug mostly, switched at compile time in cargo.toml)
use env_logger::Builder;

#[macro_use]
extern crate lazy_static;

pub mod api;
pub mod dist;
pub mod flatten;
pub mod hnsw;
pub mod hnswio;
pub mod libext;
pub mod prelude;

lazy_static! {
    static ref LOG: u64 = {
        let res = 1;
        res
    };
}

// install a logger facility
#[allow(dead_code)]
fn init_log() -> u64 {
    Builder::from_default_env().init();
    println!("\n ************** initializing logger *****************\n");
    return 1;
}
