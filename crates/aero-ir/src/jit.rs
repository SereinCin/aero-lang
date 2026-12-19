use inkwell::module::Module;

use crate::aot::OptLevel;

/// Compile and execute the module's `main` in memory via MCJIT.
pub fn run_jit(module: &Module, opt: OptLevel) -> Result<(), String> {
    // JIT 只在宿主上跑，符号先按宿主平台改一遍。不改的话 MCJIT 解析不到
    // `_snprintf` / `_putenv_s`（glibc 里没有这两个名字），重定位成 0 之后
    // 一调用就段错误。
    crate::aot::retarget_crt_symbols(module, crate::aot::host_target_triple());
    let engine = module
        .create_jit_execution_engine(opt.inkwell())
        .map_err(|e| format!("failed to create JIT execution engine: {e}"))?;

    unsafe {
        // main now has the standard C signature `main(argc, argv)` (M1.2 CLI
        // arguments). JIT runs without arguments: argc = 0, argv = null.
        type MainFn = unsafe extern "C" fn(i32, *const *const std::os::raw::c_char) -> i64;
        let main = engine
            .get_function::<MainFn>("main")
            .map_err(|e| format!("failed to get main function: {e}"))?;
        main.call(0, std::ptr::null());
    }
    Ok(())
}
