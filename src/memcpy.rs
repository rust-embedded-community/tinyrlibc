use core::ffi::{c_char, c_void};

#[cfg_attr(feature = "memcpy", no_mangle)]
pub unsafe extern "C" fn memcpy(dest: *mut c_void, src: *const c_void, n: usize) -> *mut c_void{
    let ptr1 = dest as *mut c_char;
    let ptr2 = src as *const c_char;
    let mut idx: usize = 0;
    loop{
        if idx == n{
            break;
        }
        *ptr1.add(idx) = *ptr2.add(idx);
        idx += 1;
    }
    dest
}
#[cfg(test)]
mod test {
    use core::{ffi::c_void, ptr::null};
    use crate::memcpy;

	#[test]
	fn normal() {
		let src = c"hi";
		let mut dest = *b"abcdef";
		let result = unsafe { memcpy(dest.as_mut_ptr().cast(), src.as_ptr().cast(), src.count_bytes()+1) };
		assert_eq!(
			unsafe { core::slice::from_raw_parts(result as *const u8, 6) },
			*b"hi\0def"
		);
	}

}
