//! The two memory kinds the firmware asks for, both backed by the PC's memory.
#![no_std]
use allocator_api2::alloc::{AllocError, Allocator, Global, Layout};
use core::ptr::NonNull;

pub struct ExternalMemory;
pub struct InternalMemory;

macro_rules! global {
    ($t:ty) => {
        unsafe impl Allocator for $t {
            fn allocate(&self, l: Layout) -> Result<NonNull<[u8]>, AllocError> {
                Global.allocate(l)
            }
            unsafe fn deallocate(&self, p: NonNull<u8>, l: Layout) {
                unsafe { Global.deallocate(p, l) }
            }
        }
    };
}
global!(ExternalMemory);
global!(InternalMemory);
