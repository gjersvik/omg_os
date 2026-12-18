use std::fmt::Arguments;

fn main() {
    omg_os_core::api::set_writer(writer);

    omg_os_core::main();
}

fn writer(args: Arguments<'_>) {
    print!("{args}");
}
