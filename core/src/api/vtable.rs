use core::fmt::Arguments;

pub struct Vtable {
    pub write_args: fn(args: Arguments<'_>),
    pub since_boot_ns: fn() -> i64,
}

pub unsafe fn init(vtable: Vtable) {
    unsafe { VT = vtable }
}

pub fn write_args(args: Arguments<'_>) {
    unsafe { (VT.write_args)(args) }
}

pub fn since_boot_ns() -> i64 {
    unsafe { (VT.since_boot_ns)() }
}

static mut VT: Vtable = Vtable {
    write_args: write_args_panic,
    since_boot_ns: since_boot_ns_panic,
};

fn write_args_panic(_args: Arguments<'_>) {
    unimplemented!()
}

fn since_boot_ns_panic() -> i64 {
    unimplemented!()
}
