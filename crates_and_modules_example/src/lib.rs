mod sensors;

pub use crate::sensors::thermo;

pub fn report() {
    println!("{} °C", thermo::read());
}
