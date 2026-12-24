use core::fmt::Arguments;

pub struct Vtable {
    pub write_args: fn(args: Arguments<'_>),
}

pub unsafe fn init(vtable: Vtable) {
    unsafe { VT = vtable }
}

pub fn write_args(args: Arguments<'_>) {
    unsafe { (VT.write_args)(args) }
}

static mut VT: Vtable = Vtable {
    write_args: panic_writer,
};

fn panic_writer(_args: Arguments<'_>) {
    unimplemented!()
}
