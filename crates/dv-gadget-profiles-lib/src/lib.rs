use interoptopus::{
    ffi_function, function, patterns::slice::FFISliceMut, Inventory, InventoryBuilder,
};

use std::str;

#[ffi_function]
#[no_mangle]
pub extern "C" fn hello_world(mut template: FFISliceMut<u8>) -> i32 {
    let template_str = match str::from_utf8_mut(template.as_slice_mut()) {
        Ok(str) => str,
        Err(_) => return -1,
    };

    let other = template_str.replace("[who am i]", "from Rust!");
    template.swap_with_slice(&mut other.into_bytes());

    0
}

pub fn ffi_inventory() -> Inventory {
    InventoryBuilder::new()
        .register(function!(hello_world))
        .inventory()
}
