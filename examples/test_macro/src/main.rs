use zeta_macros::zeta;

#[zeta(fusion = true, tile = 32)]
fn add_kernel() {}

fn main() {
    println!("{:#?}", add_kernel::kernel());
}
