#![no_main]
#![no_std]

extern crate alloc;

use core::ptr::NonNull;
use log::info;
use uefi::mem::memory_map::MemoryType;
use uefi::prelude::*;
use uefi::proto::media::file::File;
use uefi::proto::media::fs::SimpleFileSystem;
use uefi::CStr16;
use uefi::{boot, system};

const SNAPBOOT_VERSION: &str = "0.1.0";

#[entry]
fn main() -> Status {
    // Initialize UEFI helpers - this replaces the old init pattern
    uefi::helpers::init().unwrap();

    info!("SnapBoot {} starting up", SNAPBOOT_VERSION);

    // Display basic system information
    display_system_info();

    // Test memory services
    test_memory_services();

    // Test file system access
    test_filesystem_access();

    info!("SnapBoot initialization complete - exiting gracefully");

    // Wait for a moment so we can see the output
    boot::stall(2_000_000); // 2 seconds

    Status::SUCCESS
}

fn display_system_info() {
    info!("=== System Information ===");

    // UEFI revision
    let uefi_revision = system::uefi_revision();
    info!(
        "UEFI Revision: {}.{}",
        uefi_revision.major(),
        uefi_revision.minor()
    );

    // Firmware vendor - this returns &CStr16 directly, not a Result
    let vendor = system::firmware_vendor();
    info!("Firmware Vendor: {}", vendor);

    // Firmware revision
    info!("Firmware Revision: {}", system::firmware_revision());

    info!("=== End System Information ===");
}

fn test_memory_services() {
    info!("=== Testing Memory Services ===");

    // Get memory map - use the memory_map function directly
    match boot::memory_map(MemoryType::LOADER_DATA) {
        Ok(_memory_map) => {
            info!("Successfully obtained memory map");
            // For Module 1.1, we just need to verify we can get the memory map
            // Detailed memory map analysis will be implemented in Module 1.2 (UEFI Services Interface)
            info!("Memory map retrieval test passed - detailed analysis will be implemented in Module 1.2");
        }
        Err(e) => {
            info!("Failed to get memory map: {:?}", e);
        }
    }

    // Test memory allocation
    match boot::allocate_pages(
        boot::AllocateType::AnyPages,
        MemoryType::LOADER_DATA,
        1, // 1 page = 4KB
    ) {
        Ok(addr) => {
            info!(
                "Successfully allocated 1 page at address: 0x{:x}",
                addr.as_ptr() as usize
            );

            // Free the allocated memory
            unsafe {
                if let Err(e) = boot::free_pages(addr, 1) {
                    info!("Warning: Failed to free allocated pages: {:?}", e);
                } else {
                    info!("Successfully freed allocated pages");
                }
            }
        }
        Err(e) => {
            info!("Failed to allocate memory: {:?}", e);
        }
    }

    info!("=== End Memory Services Test ===");
}

fn test_filesystem_access() {
    info!("=== Testing Filesystem Access ===");

    // Try to get a handle for SimpleFileSystem protocol
    match boot::get_handle_for_protocol::<SimpleFileSystem>() {
        Ok(handle) => {
            info!("SimpleFileSystem protocol found on handle: {:?}", handle);

            // Try to open the protocol
            match boot::open_protocol_exclusive::<SimpleFileSystem>(handle) {
                Ok(mut file_system) => {
                    match file_system.open_volume() {
                        Ok(mut root_dir) => {
                            info!("Successfully opened root volume");

                            // Try to create a test file
                            let mut filename_buf = [0; 32];
                            let test_filename =
                                CStr16::from_str_with_buf("snapboot-test.txt", &mut filename_buf)
                                    .expect("Failed to create filename");

                            match root_dir.open(
                                test_filename,
                                uefi::proto::media::file::FileMode::CreateReadWrite,
                                uefi::proto::media::file::FileAttribute::empty(),
                            ) {
                                Ok(mut test_file) => {
                                    info!("Successfully created test file");

                                    info!("File creation test passed - write functionality will be implemented in Module 1.3");
                                    // Close the file
                                    drop(test_file);
                                }
                                Err(e) => {
                                    info!("Failed to create test file: {:?}", e);
                                }
                            }
                        }
                        Err(e) => {
                            info!("Failed to open root volume: {:?}", e);
                        }
                    }
                }
                Err(e) => {
                    info!("Failed to open SimpleFileSystem protocol: {:?}", e);
                }
            }
        }
        Err(e) => {
            info!("SimpleFileSystem protocol not found: {:?}", e);
        }
    }

    info!("=== End Filesystem Access Test ===");
}
