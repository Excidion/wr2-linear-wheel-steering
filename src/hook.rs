//! Redirects the game's analog steering code through a small code cave.


use crate::{steering, win};

// Offsets into x64\WR2_PC.exe (GOG build).
const HOOK: usize = 0xE2CB; // movss xmm12, [1.2]: start of the analog steering aid
const RESUME_ORIGINAL: usize = 0xE2D4; // instruction after it
const AFTER_AID: usize = 0xE250; // where both steering paths continue
const CONSTANT_1_2: usize = 0x1EE794;
const INPUT_ARRAY: usize = 0x239050; // steering axis, stride r15 * 8

const HOOK_BYTES: [u8; 9] = [0xF3, 0x44, 0x0F, 0x10, 0x25, 0xC0, 0x04, 0x1E, 0x00];
const AFTER_AID_BYTES: [u8; 9] = [0xF3, 0x44, 0x0F, 0x10, 0x3D, 0x77, 0x04, 0x1E, 0x00];

struct Targets {
    enabled: u64,
    input_array: u64,
    steer: u64,
    after_aid: u64,
    constant: u64,
    resume: u64,
}

/// Machine code run in place of the hooked instruction.
///
/// `edi` is the game's control mode (1 = wheel), `rbx` the car, `r15` the input
/// slot. The original code calls functions from this same point, so the stack
/// is aligned and no volatile register is live.
fn cave(t: &Targets) -> Vec<u8> {
    fn mov_rax(code: &mut Vec<u8>, value: u64) {
        code.extend([0x48, 0xB8]);
        code.extend(value.to_le_bytes());
    }
    fn jmp(code: &mut Vec<u8>, target: u64) {
        code.extend([0xFF, 0x25, 0, 0, 0, 0]); // jmp [rip+0]
        code.extend(target.to_le_bytes());
    }

    let mut wheel = Vec::new();
    wheel.extend([0x48, 0x89, 0xD9]); // mov rcx, rbx
    mov_rax(&mut wheel, t.input_array);
    wheel.extend([0xF3, 0x42, 0x0F, 0x10, 0x0C, 0xF8]); // movss xmm1, [rax+r15*8]
    mov_rax(&mut wheel, t.steer);
    wheel.extend([0xFF, 0xD0]); // call rax
    jmp(&mut wheel, t.after_aid);

    let mut check = Vec::new();
    mov_rax(&mut check, t.enabled);
    check.extend([0x80, 0x38, 0x00]); // cmp byte [rax], 0
    check.extend([0x74, wheel.len() as u8]); // je original

    let mut code = vec![0x85, 0xFF]; // test edi, edi
    code.extend([0x74, (check.len() + wheel.len()) as u8]); // jz original (gamepad)
    code.extend(check);
    code.extend(wheel);

    // original: redo the overwritten instruction and carry on
    mov_rax(&mut code, t.constant);
    code.extend([0xF3, 0x44, 0x0F, 0x10, 0x20]); // movss xmm12, [rax]
    jmp(&mut code, t.resume);
    code
}

/// Memory within reach of a 32-bit relative jump from `near`.
unsafe fn allocate_near(near: usize, size: usize) -> Option<*mut u8> {
    (1..0x4000usize).find_map(|step| {
        let address = (near & !0xFFFF).checked_sub(step * 0x10000)?;
        let memory = win::VirtualAlloc(
            address as *mut u8,
            size,
            win::MEM_COMMIT_RESERVE,
            win::PAGE_READWRITE,
        );
        (!memory.is_null()).then_some(memory)
    })
}

pub unsafe fn install() -> Result<(), String> {
    let base = win::GetModuleHandleW(std::ptr::null());
    let pe = base.add(0x3C).cast::<u32>().read_unaligned() as usize;
    let image_size = base.add(pe + 24 + 56).cast::<u32>().read_unaligned() as usize;
    let matches = |offset: usize, expected: &[u8]| {
        offset + expected.len() <= image_size
            && std::slice::from_raw_parts(base.add(offset), expected.len()) == expected
    };
    if image_size <= INPUT_ARRAY
        || !matches(HOOK, &HOOK_BYTES)
        || !matches(AFTER_AID, &AFTER_AID_BYTES)
    {
        return Err("unsupported game executable (only the 64-bit GOG build is known)".into());
    }

    let address = |offset: usize| base as u64 + offset as u64;
    let code = cave(&Targets {
        enabled: steering::ENABLED.as_ptr() as u64,
        input_array: address(INPUT_ARRAY),
        steer: steering::wheel_steer as *const () as u64,
        after_aid: address(AFTER_AID),
        constant: address(CONSTANT_1_2),
        resume: address(RESUME_ORIGINAL),
    });

    let memory = allocate_near(base as usize, code.len()).ok_or("no memory near the game")?;
    std::ptr::copy_nonoverlapping(code.as_ptr(), memory, code.len());
    let mut old = 0;
    if win::VirtualProtect(memory, code.len(), win::PAGE_EXECUTE_READ, &mut old) == 0 {
        return Err("could not make the code cave executable".into());
    }

    let site = base.add(HOOK);
    let relative = memory as i64 - (site as i64 + 5);
    let relative = i32::try_from(relative).map_err(|_| "code cave out of range")?;
    let mut jump = [0x90u8; 9];
    jump[0] = 0xE9;
    jump[1..5].copy_from_slice(&relative.to_le_bytes());

    if win::VirtualProtect(site, jump.len(), win::PAGE_EXECUTE_READWRITE, &mut old) == 0 {
        return Err("could not unprotect the game code".into());
    }
    std::ptr::copy_nonoverlapping(jump.as_ptr(), site, jump.len());
    win::VirtualProtect(site, jump.len(), old, &mut old);
    win::FlushInstructionCache(win::GetCurrentProcess(), site, jump.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Prints the cave with recognisable addresses for external emulation.
    #[test]
    fn dump_cave() {
        let code = cave(&Targets {
            enabled: 0x5000_0000,
            input_array: 0x6000_0000,
            steer: 0x7000_0000,
            after_aid: 0x7100_0000,
            constant: 0x5000_0100,
            resume: 0x7200_0000,
        });
        let hex: String = code.iter().map(|b| format!("{b:02x}")).collect();
        println!("CAVE {hex}");
    }
}
