//! Errors a `my_lang` program can hit while it runs, such as dividing by zero.
//!
//! `my_lang` has no exceptions, so a failing operation can't stop the program
//! by itself. Instead the generated code records the first error in a
//! module global, [`ERROR_GLOBAL`], keeps going with a harmless value (a
//! program has no side effects inside a call, so nothing it does afterwards
//! is seen), and the caller checks the global once the call returns:
//! [`crate::jit::JitRunner::call`] turns it into an error, and the `main`
//! that [`crate::aot::build_executable`] writes prints it on standard error
//! and exits with status 1.
//!
//! The global holds 0 while nothing has gone wrong, otherwise the
//! [`RuntimeError::code`] of the first error.

use inkwell::builder::BuilderError;
use inkwell::context::Context;
use inkwell::module::Module;

/// The module global that holds the code of the first runtime error.
pub const ERROR_GLOBAL: &str = "my_lang_runtime_error";

/// A function [`add_take_error_function`] adds for the JIT: it returns
/// [`ERROR_GLOBAL`] and sets it back to 0.
pub const TAKE_ERROR_FUNCTION: &str = "my_lang_take_runtime_error";

/// An error a program hit while it ran.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeError {
    /// `a / 0`.
    DivisionByZero,
    /// `i64::MIN / -1`: the result doesn't fit in 64 bits.
    DivisionOverflow,
}

impl RuntimeError {
    /// Every runtime error, in code order.
    pub const ALL: [RuntimeError; 2] =
        [RuntimeError::DivisionByZero, RuntimeError::DivisionOverflow];

    /// The value stored in [`ERROR_GLOBAL`] for this error. Never 0.
    #[must_use]
    pub const fn code(self) -> u64 {
        match self {
            RuntimeError::DivisionByZero => 1,
            RuntimeError::DivisionOverflow => 2,
        }
    }

    /// The error for a value read from [`ERROR_GLOBAL`], or `None` for 0
    /// (no error) and for codes no error has.
    #[must_use]
    pub fn from_code(code: i64) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|error| i64::try_from(error.code()) == Ok(code))
    }

    /// What went wrong, in words.
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            RuntimeError::DivisionByZero => "division by zero",
            RuntimeError::DivisionOverflow => {
                "division overflow: the result doesn't fit in a 64-bit integer"
            }
        }
    }
}

impl std::fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for RuntimeError {}

/// Add [`TAKE_ERROR_FUNCTION`] to `module`, if its code can record an error
/// (it has an [`ERROR_GLOBAL`]). Returns whether it was added.
///
/// # Errors
///
/// Returns the builder's error if LLVM rejects an instruction.
pub fn add_take_error_function<'ctx>(
    context: &'ctx Context,
    module: &Module<'ctx>,
) -> Result<bool, BuilderError> {
    let Some(global) = module.get_global(ERROR_GLOBAL) else {
        return Ok(false);
    };
    let i64_type = context.i64_type();
    let function = module.add_function(TAKE_ERROR_FUNCTION, i64_type.fn_type(&[], false), None);
    let builder = context.create_builder();
    builder.position_at_end(context.append_basic_block(function, "entry"));
    let code = builder.build_load(i64_type, global.as_pointer_value(), "code")?;
    builder.build_store(global.as_pointer_value(), i64_type.const_zero())?;
    builder.build_return(Some(&code))?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip_and_zero_is_no_error() {
        for error in RuntimeError::ALL {
            assert_ne!(error.code(), 0);
            assert_eq!(
                RuntimeError::from_code(error.code().cast_signed()),
                Some(error)
            );
        }
        assert_eq!(RuntimeError::from_code(0), None);
        assert_eq!(RuntimeError::from_code(99), None);
    }
}
