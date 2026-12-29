// rustc'nin çağırdığı dlltool'un yerine geçer: .def dosyasından GNU import kütüphanesi üretir.
use implib::{Flavor, ImportLibrary, MachineType};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let get = |f: &str| a.iter().position(|x| x == f).map(|i| a[i + 1].clone());
    let def = std::fs::read_to_string(get("-d").expect("-d")).expect("def");
    let dll = get("-D").expect("-D");
    let body = def.lines().filter(|l| !l.trim_start().starts_with("LIBRARY")).collect::<Vec<_>>().join("\n");
    let lib = ImportLibrary::new(&format!("LIBRARY \"{dll}\"\n{body}\n"), MachineType::AMD64, Flavor::Gnu).expect("implib");
    lib.write_to(&mut std::fs::File::create(get("-l").expect("-l")).expect("out")).expect("write");
}
