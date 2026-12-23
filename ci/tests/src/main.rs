#![no_std]
#![no_main]
#![feature(asm_experimental_arch)]

#[cfg(not(feature = "stub-only"))]
extern crate alloc;

use psp::test_runner::TestRunner;

mod bmp_screenshot_test;
mod gum_test;
mod lwmutex_test;
mod math_test;
mod vfpu_test;
mod vram_test;

psp::module!("ci_tests", 1, 1);

fn psp_main() {
    let tests = &[
        bmp_screenshot_test::test_main,
        gum_test::test_main,
        lwmutex_test::test_main,
        math_test::test_main,
        vfpu_test::test_main,
        vram_test::test_main,
    ];

    let mut runner = TestRunner::new_file_runner();
    runner.start_run();

    for test in tests {
        runner.run(test);
    }

    runner.finish_run();
}
