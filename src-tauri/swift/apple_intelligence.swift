import Dispatch
import Foundation
import FoundationModels

@available(macOS 26.0, *)
@Generable
private struct CleanedTranscript: Sendable {
    let cleanedText: String
}

// MARK: - Swift implementation for Apple LLM integration
// This file is compiled via Cargo build script for Apple Silicon targets

private typealias ResponsePointer = UnsafeMutablePointer<AppleLLMResponse>

private func duplicateCString(_ text: String) -> UnsafeMutablePointer<CChar>? {
    return text.withCString { basePointer in
        guard let duplicated = strdup(basePointer) else {
            return nil
        }
        return duplicated
    }
}

@_cdecl("is_apple_intelligence_available")
public func isAppleIntelligenceAvailable() -> Int32 {
    guard #available(macOS 26.0, *) else {
        return 0
    }

    let model = SystemLanguageModel.default
    switch model.availability {
    case .available:
        return 1
    case .unavailable:
        return 0
    }
}

/// Load the on-device model ahead of the first rewrite (called as a take
/// starts), so the first answer of a session doesn't pay for the load.
@_cdecl("prewarm_apple_intelligence")
public func prewarmAppleIntelligence() {
    guard #available(macOS 26.0, *) else { return }
    let model = SystemLanguageModel(guardrails: .permissiveContentTransformations)
    guard model.availability == .available else { return }
    LanguageModelSession(model: model).prewarm()
}

@_cdecl("process_text_with_system_prompt_apple")
public func processTextWithSystemPrompt(
    _ systemPrompt: UnsafePointer<CChar>,
    _ userContent: UnsafePointer<CChar>,
    maxTokens: Int32,
    guided: Int32
) -> UnsafeMutablePointer<AppleLLMResponse> {
    let swiftSystemPrompt = String(cString: systemPrompt)
    let swiftUserContent = String(cString: userContent)
    let responsePtr = ResponsePointer.allocate(capacity: 1)
    responsePtr.initialize(to: AppleLLMResponse(response: nil, success: 0, error_message: nil))

    guard #available(macOS 26.0, *) else {
        responsePtr.pointee.error_message = duplicateCString(
            "Apple Intelligence requires macOS 26 or newer."
        )
        return responsePtr
    }

    // Rewriting someone's own words: the permissive mode stops ordinary
    // dictation (a swear, a medical note) from tripping a guardrail error.
    // It applies to plain string answers only.
    let model = SystemLanguageModel(guardrails: .permissiveContentTransformations)
    guard model.availability == .available else {
        responsePtr.pointee.error_message = duplicateCString(
            "Apple Intelligence is not currently available on this device."
        )
        return responsePtr
    }

    let tokenLimit = max(0, Int(maxTokens))
    let timeoutSeconds = 20
    let semaphore = DispatchSemaphore(value: 0)

    // Thread-safe container to pass results from async task back to calling thread
    final class ResultBox: @unchecked Sendable {
        private let lock = NSLock()
        private var _response: String?
        private var _error: String?

        func setResponse(_ value: String) {
            lock.lock()
            _response = value
            lock.unlock()
        }

        func setError(_ value: String) {
            lock.lock()
            _error = value
            lock.unlock()
        }

        func snapshot() -> (String?, String?) {
            lock.lock()
            defer { lock.unlock() }
            return (_response, _error)
        }
    }
    let box = ResultBox()

    let task = Task.detached(priority: .userInitiated) {
        defer { semaphore.signal() }
        do {
            // Greedy: the same words get the same rewrite every time.
            // Greedy can repeat itself until the timeout: a rewrite is never
            // much longer than what was said, so cap it by the input (about
            // three characters a token, room for an email's frame).
            let cap = tokenLimit > 0
                ? tokenLimit
                : min(1200, max(120, swiftUserContent.count / 2 + 160))
            let options = GenerationOptions(
                sampling: .greedy,
                maximumResponseTokens: cap
            )
            var output: String

            do {
                // Guided: the second try after a refused answer. The typed
                // answer keeps the model to rewriting, at some cost in speed.
                if guided != 0 {
                    struct UseGuided: Error {}
                    throw UseGuided()
                }
                let session = LanguageModelSession(
                    model: model,
                    instructions: swiftSystemPrompt
                )
                output = try await session.respond(
                    to: swiftUserContent,
                    options: options
                ).content
            } catch {
                if Task.isCancelled { return }
                // A refusal, a context error or a guided request: a typed
                // answer on the default model.
                let session = LanguageModelSession(
                    model: SystemLanguageModel.default,
                    instructions: swiftSystemPrompt
                )
                output = try await session.respond(
                    to: swiftUserContent,
                    generating: CleanedTranscript.self,
                    options: options
                ).content.cleanedText
            }

            if !Task.isCancelled {
                box.setResponse(output)
            }
        } catch {
            if !Task.isCancelled {
                box.setError(error.localizedDescription)
            }
        }
    }

    let waitResult = semaphore.wait(timeout: .now() + .seconds(timeoutSeconds))
    if waitResult == .timedOut {
        task.cancel()
        responsePtr.pointee.error_message = duplicateCString(
            "Apple Intelligence timed out after \(timeoutSeconds)s."
        )
        return responsePtr
    }

    // Write to responsePtr on the calling thread after task completes
    let (responseText, errorText) = box.snapshot()
    if let response = responseText {
        responsePtr.pointee.response = duplicateCString(response)
        responsePtr.pointee.success = 1
    } else {
        responsePtr.pointee.error_message = duplicateCString(errorText ?? "Unknown error")
    }

    return responsePtr
}

@_cdecl("free_apple_llm_response")
public func freeAppleLLMResponse(_ response: UnsafeMutablePointer<AppleLLMResponse>?) {
    guard let response = response else { return }

    if let responseStr = response.pointee.response {
        free(UnsafeMutablePointer(mutating: responseStr))
    }

    if let errorStr = response.pointee.error_message {
        free(UnsafeMutablePointer(mutating: errorStr))
    }

    response.deallocate()
}