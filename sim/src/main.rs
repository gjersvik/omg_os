use std::fmt::Arguments;

fn main() {
    omg_os_core::set_writer(writer);

    omg_os_core::main();
}

fn writer(args: Arguments<'_>) {
    print!("{args}");
}
