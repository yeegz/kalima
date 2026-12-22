use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use std::sync::atomic::{AtomicUsize, Ordering};

// Define the response structure from Swift
#[repr(C)]
pub struct AppleLLMResponse {
    pub response: *mut c_char,
    pub success: c_int,
    pub error_message: *mut c_char,
}

// Link to the Swift functions
extern "C" {
    pub fn is_apple_intelligence_available() -> c_int;
    pub fn free_apple_llm_response(response: *mut AppleLLMResponse);
    fn prewarm_apple_intelligence();
}

/// Load the on-device model ahead of the take's rewrite, off the caller's
/// thread. Cheap when it is already loaded.
pub fn prewarm() {
    std::thread::spawn(|| unsafe { prewarm_apple_intelligence() });
}

// Safe wrapper functions
pub fn check_apple_intelligence_availability() -> bool {
    unsafe { is_apple_intelligence_available() == 1 }
}

// Link to the Swift function for system prompt support
extern "C" {
    pub fn process_text_with_system_prompt_apple(
        system_prompt: *const c_char,
        user_content: *const c_char,
        max_tokens: i32,
        guided: i32,
    ) -> *mut AppleLLMResponse;
    fn write_session_notes_apple(
        system_prompt: *const c_char,
        transcript: *const c_char,
        kind: i32,
        timeout_seconds: i32,
    ) -> *mut AppleLLMResponse;
    fn stop_session_notes_apple();
}

/// What a request for notes ends with when it made way for a dictation.
pub const STEPPED_ASIDE: &str = "Stepped aside for a dictation.";

/// How many rewrites someone is waiting for.
static WAITED_FOR: AtomicUsize = AtomicUsize::new(0);

/// Someone is waiting for the model, which does one thing at a time: until
/// this is dropped no notes are written, and any being written stop. They ask
/// again afterwards.
pub struct GoesFirst(());

impl GoesFirst {
    pub fn now() -> Self {
        WAITED_FOR.fetch_add(1, Ordering::SeqCst);
        unsafe { stop_session_notes_apple() }
        Self(())
    }

    pub fn anyone() -> bool {
        WAITED_FOR.load(Ordering::SeqCst) > 0
    }
}

impl Drop for GoesFirst {
    fn drop(&mut self) {
        WAITED_FOR.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Which notes to ask for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotesAsked {
    Talk = 0,
    Lecture = 1,
    /// Only what has to be done, and dates.
    Plans = 2,
}

/// Notes for part of a session as JSON, in the shape `sessions::notes` reads.
pub fn session_notes(system: &str, transcript: &str, asked: NotesAsked) -> Result<String, String> {
    // Seen: 9 to 16 s for a piece on an M1 Pro. The answer's length is capped,
    // so longer means the computer is busy: giving up early only throws away
    // what is already written.
    const TIMEOUT_SECONDS: i32 = 150;
    let system = CString::new(system).map_err(|e| e.to_string())?;
    let transcript = CString::new(transcript).map_err(|e| e.to_string())?;
    read_response(unsafe {
        write_session_notes_apple(
            system.as_ptr(),
            transcript.as_ptr(),
            asked as i32,
            TIMEOUT_SECONDS,
        )
    })
}

/// A dictated request in its parts, as the JSON `prompt_style::Parts` reads.
pub fn prompt_parts(system: &str, said: &str) -> Result<String, String> {
    const KIND: i32 = 3;
    const TIMEOUT_SECONDS: i32 = 25;
    let system = CString::new(system).map_err(|e| e.to_string())?;
    let said = CString::new(said).map_err(|e| e.to_string())?;
    read_response(unsafe {
        write_session_notes_apple(system.as_ptr(), said.as_ptr(), KIND, TIMEOUT_SECONDS)
    })
}

/// Process text with Apple Intelligence using separate system prompt and user content
pub fn process_text_with_system_prompt(
    system_prompt: &str,
    user_content: &str,
    max_tokens: i32,
) -> Result<String, String> {
    process_text(system_prompt, user_content, max_tokens, false)
}

/// As above; `guided` asks for a typed answer, which keeps the model to
/// rewriting (slower, used as the second try after a refused answer).
pub fn process_text(
    system_prompt: &str,
    user_content: &str,
    max_tokens: i32,
    guided: bool,
) -> Result<String, String> {
    let system_cstr = CString::new(system_prompt).map_err(|e| e.to_string())?;
    let user_cstr = CString::new(user_content).map_err(|e| e.to_string())?;

    let response_ptr = unsafe {
        process_text_with_system_prompt_apple(
            system_cstr.as_ptr(),
            user_cstr.as_ptr(),
            max_tokens,
            i32::from(guided),
        )
    };

    read_response(response_ptr)
}

/// The text or the error of an answer from Swift, which is freed.
fn read_response(response_ptr: *mut AppleLLMResponse) -> Result<String, String> {
    if response_ptr.is_null() {
        return Err("Null response from Apple LLM".to_string());
    }

    let response = unsafe { &*response_ptr };

    let result = if response.success == 1 {
        if response.response.is_null() {
            Ok(String::new())
        } else {
            let c_str = unsafe { CStr::from_ptr(response.response) };
            let rust_str = c_str.to_string_lossy().into_owned();
            Ok(rust_str)
        }
    } else {
        let error_c_str = if !response.error_message.is_null() {
            unsafe { CStr::from_ptr(response.error_message) }
        } else {
            c"Unknown error"
        };
        let error_msg = error_c_str.to_string_lossy().into_owned();
        Err(error_msg)
    };

    // Clean up the response
    unsafe { free_apple_llm_response(response_ptr) };

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_availability() {
        let available = check_apple_intelligence_availability();
        println!("Apple Intelligence available: {}", available);
    }
}
