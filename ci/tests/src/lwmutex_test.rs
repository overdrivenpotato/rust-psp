//! Regression tests for the lightweight mutex imports, which `std::sync::Mutex` is built on.
//!
//! Lock, try-lock and unlock were once imported from a library that does not export them, so the
//! calls did nothing. The lock count in the work area shows whether they reached the firmware.

use core::ptr::null_mut;
use core::sync::atomic::{AtomicBool, Ordering};
use psp::sys::{self, SceKernelLwMutexWork, SceUid};
use psp::test_runner::TestRunner;
use psp::thread;

pub fn test_main(test_runner: &mut TestRunner) {
    let mut work = SceKernelLwMutexWork {
        lock_count: 0,
        lock_thread: SceUid(0),
        attr: 0,
        num_wait_threads: 0,
        uid: SceUid(0),
        pad: [0; 3],
    };
    let work: *mut SceKernelLwMutexWork = &mut work;
    // The firmware changes the work area behind the compiler's back.
    let count = || unsafe { (&raw const (*work).lock_count).read_volatile() };

    // Attribute 0: not recursive, as std creates it.
    let created =
        unsafe { sys::sceKernelCreateLwMutex(work, b"ci_lwmutex\0".as_ptr(), 0, 0, null_mut()) };
    test_runner.check("lwmutex_create", created, 0);

    let locked = unsafe { sys::sceKernelLockLwMutex(work, 1, null_mut()) };
    test_runner.check("lwmutex_lock", (locked, count()), (0, 1));

    let again = unsafe { sys::sceKernelTryLockLwMutex(work, 1) };
    test_runner.check(
        "lwmutex_try_lock_fails_while_held",
        (again < 0, count()),
        (true, 1),
    );

    let unlocked = unsafe { sys::sceKernelUnlockLwMutex(work, 1) };
    test_runner.check("lwmutex_unlock", (unlocked, count()), (0, 0));

    let retried = unsafe { sys::sceKernelTryLockLwMutex(work, 1) };
    test_runner.check("lwmutex_try_lock_when_free", (retried, count()), (0, 1));
    unsafe { sys::sceKernelUnlockLwMutex(work, 1) };

    let locked_cb = unsafe { sys::sceKernelLockLwMutexCB(work, 1, null_mut()) };
    test_runner.check("lwmutex_lock_cb", (locked_cb, count()), (0, 1));
    unsafe { sys::sceKernelUnlockLwMutex(work, 1) };

    unsafe { sys::sceKernelLockLwMutex(work, 1, null_mut()) };
    let relocked = unsafe { sys::sceKernelLockLwMutex(work, 1, null_mut()) };
    test_runner.check(
        "lwmutex_relock_by_owner_is_an_error",
        (relocked < 0, count()),
        (true, 1),
    );
    unsafe { sys::sceKernelUnlockLwMutex(work, 1) };

    check_contention(test_runner, work);

    let deleted = unsafe { sys::sceKernelDeleteLwMutex(work) };
    test_runner.check("lwmutex_delete", deleted, 0);
}

/// A second thread is kept out while this one holds the mutex, and gets it afterwards.
fn check_contention(test_runner: &mut TestRunner, work: *mut SceKernelLwMutexWork) {
    static ACQUIRED: AtomicBool = AtomicBool::new(false);
    // Raw pointers are not `Send`. `work` outlives both threads, which are joined below.
    let addr = work as usize;

    unsafe { sys::sceKernelLockLwMutex(work, 1, null_mut()) };

    let refused = thread::spawn(b"lwmutex_refused\0", move || {
        let work = addr as *mut SceKernelLwMutexWork;
        let mut timeout_us = 2_000;
        let tried = unsafe { sys::sceKernelTryLockLwMutex(work, 1) };
        let timed = unsafe { sys::sceKernelLockLwMutex(work, 1, &mut timeout_us) };
        (tried < 0 && timed < 0) as i32
    })
    .and_then(|t| t.join());
    test_runner.check("lwmutex_held_refuses_other_thread", refused.ok(), Some(1));

    let waiter = thread::spawn(b"lwmutex_waiter\0", move || {
        let work = addr as *mut SceKernelLwMutexWork;
        // Only reached if the mutex is never released: fail the check instead of hanging the suite.
        let mut timeout_us = 1_000_000;
        let locked = unsafe { sys::sceKernelLockLwMutex(work, 1, &mut timeout_us) };
        ACQUIRED.store(true, Ordering::SeqCst);
        unsafe { sys::sceKernelUnlockLwMutex(work, 1) };
        locked
    });
    // Long enough for the waiter to run and block.
    thread::sleep_ms(20);
    let early = ACQUIRED.load(Ordering::SeqCst);
    unsafe { sys::sceKernelUnlockLwMutex(work, 1) };
    let locked = waiter.and_then(|t| t.join());
    test_runner.check(
        "lwmutex_blocks_other_thread_until_unlock",
        (early, locked.ok(), ACQUIRED.load(Ordering::SeqCst)),
        (false, Some(0), true),
    );
}
