import Dispatch
import Foundation
import FoundationModels
import NaturalLanguage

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
                : min(1800, max(120, swiftUserContent.count / 2 + 160))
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

// MARK: - Session notes

@available(macOS 26.0, *)
@Generable
private struct NotePoint: Sendable, Encodable {
    @Guide(description: "One full sentence of 12 to 25 words that makes sense on its own, with the reason, number or name that was said")
    let text: String
    @Guide(description: "The time in brackets at the start of the line it comes from, such as 04:32")
    let at: String
}

@available(macOS 26.0, *)
@Generable
private struct NoteDate: Sendable, Encodable {
    @Guide(description: "The whole sentence with the day or time in it, word for word")
    let text: String
    @Guide(description: "The time in brackets at the start of the line it comes from")
    let at: String
}

@available(macOS 26.0, *)
@Generable
private struct NoteTask: Sendable, Encodable {
    @Guide(description: "Something that has to be done, as said")
    let text: String
    @Guide(description: "Who does it, as the lines name them, such as Speaker 2, or an empty string when nobody took it on")
    let owner: String
    @Guide(description: "The time in brackets at the start of the line it comes from")
    let at: String
}

@available(macOS 26.0, *)
@Generable
private struct NoteTerm: Sendable, Encodable {
    let term: String
    @Guide(description: "What the speaker said it means, in one short sentence")
    let meaning: String
}

@available(macOS 26.0, *)
@Generable
private struct NoteCard: Sendable, Encodable {
    @Guide(description: "A question that tests understanding of an idea in the lecture, never about homework or dates")
    let front: String
    @Guide(description: "The answer in one sentence, from the lecture")
    let back: String
    @Guide(description: "The time in brackets where the answer is said")
    let at: String
}

@available(macOS 26.0, *)
@Generable
private struct NoteChapter: Sendable, Encodable {
    @Guide(description: "The topic in two to six words")
    let title: String
    @Guide(description: "The time in brackets of its first line")
    let at: String
}

@available(macOS 26.0, *)
@Generable
private struct LectureNotes: Sendable, Encodable {
    @Guide(description: "At most seven words naming the topic")
    let title: String
    @Guide(description: "Two sentences that say what was said or taught, not only what it was about")
    let overview: String
    @Guide(description: "The main ideas taught, in order, from the start of the transcript to its end, not homework or dates", .maximumCount(5))
    let key_points: [NotePoint]
    @Guide(description: "Words the speaker explained", .maximumCount(4))
    let terms: [NoteTerm]
    @Guide(description: "Study cards", .maximumCount(3))
    let cards: [NoteCard]
    @Guide(description: "Each separate topic in order, one entry every time the speaker moves on to a new one", .maximumCount(4))
    let chapters: [NoteChapter]
    @Guide(description: "Short questions this could answer later", .maximumCount(2))
    let suggested_questions: [String]
}

@available(macOS 26.0, *)
@Generable
private struct TalkNotes: Sendable, Encodable {
    @Guide(description: "At most seven words naming the topic")
    let title: String
    @Guide(description: "Two sentences that say what was said or taught, not only what it was about")
    let overview: String
    @Guide(description: "What was said that matters, in order, told as a report and never as I", .maximumCount(5))
    let key_points: [NotePoint]
    @Guide(description: "A choice the people made together, such as a price or a plan. Never a task, a request or a fact. Empty when none", .maximumCount(4))
    let decisions: [NotePoint]
    @Guide(description: "Each separate topic in order, one entry every time the speaker moves on to a new one", .maximumCount(4))
    let chapters: [NoteChapter]
    @Guide(description: "Short questions this could answer later", .maximumCount(2))
    let suggested_questions: [String]
}

/// What has to be done and when, asked for on its own: next to everything
/// else a small model forgets it.
@available(macOS 26.0, *)
@Generable
private struct PlanNotes: Sendable, Encodable {
    @Guide(description: "Each thing that has to be done: homework, reading, exercises, what a speaker must do, needs to do or will do, and what someone asks others to do. Empty when none", .maximumCount(6))
    let action_items: [NoteTask]
    @Guide(description: "Every sentence that says when something is due or will happen, such as a deadline, an exam or a meeting, copied word for word. Empty when none", .maximumCount(5))
    let dates: [NoteDate]
    @Guide(description: "Questions asked and not answered, and what was left for another time or not covered. Empty when none", .maximumCount(3))
    let questions: [NotePoint]
}

// MARK: - Full prompt

@available(macOS 26.0, *)
@Generable
enum PromptPointKind: String, Encodable {
    case problem, request, fact, guess, limit
}

@available(macOS 26.0, *)
@Generable
struct PromptPoint: Encodable {
    @Guide(description: "problem: something that goes wrong now. request: something they want done or included. fact: a detail to know. guess: a cause or idea they are unsure of. limit: something they do not want, or that must not change")
    let kind: PromptPointKind
    @Guide(description: "That one thing as a complete, precise, well-written sentence, meaning exactly what they said. A request starts with a verb")
    let text: String
}

/// The points come first: a goal written first swallows the details.
@available(macOS 26.0, *)
@Generable
struct PromptParts: Encodable {
    @Guide(description: "Everything they said, one thing each, in order, with every number, name and condition. Leave out filler, repeats and anything they took back")
    let points: [PromptPoint]
    @Guide(description: "The main thing they want, as one instruction to an AI assistant that starts with a verb, at most 20 words. It starts with a plain verb for the work itself, such as Fix, Find, Improve, Build, Write or Plan, never Verify or Confirm")
    let goal: String
}

/// The notes' shape in words, for an answer that isn't typed.
private func notesShape(_ kind: Int32) -> String {
    let point = "{\"text\":\"\",\"at\":\"mm:ss\"}"
    let start = "\n\nAnswer with one JSON object only, no prose and no code fences, in this shape:\n"
    if kind == 2 {
        return start
            + "{\"action_items\":[{\"text\":\"\",\"owner\":\"\",\"at\":\"mm:ss\"}],\"dates\":[\(point)],\"questions\":[\(point)]}\n"
            + "At most 6 action_items, 5 dates and 3 questions."
    }
    let own = kind == 1
        ? "\"terms\":[{\"term\":\"\",\"meaning\":\"\"}],\"cards\":[{\"front\":\"\",\"back\":\"\",\"at\":\"mm:ss\"}]"
        : "\"decisions\":[\(point)]"
    return start
        + "{\"title\":\"\",\"overview\":\"\",\"key_points\":[\(point)],\(own),\"chapters\":[{\"title\":\"\",\"at\":\"mm:ss\"}],\"suggested_questions\":[\"\"]}\n"
        + "At most 5 key_points, 4 chapters, 2 suggested_questions"
        + (kind == 1 ? ", 4 terms and 3 cards." : " and 4 decisions.")
}

/// The English name of the language most of `text` is in.
private func languageName(of text: String) -> String {
    let recognizer = NLLanguageRecognizer()
    recognizer.processString(text)
    let code = recognizer.dominantLanguage?.rawValue ?? "en"
    return Locale(identifier: "en").localizedString(forLanguageCode: code) ?? "English"
}

/// The notes being written now, so a dictation can have the model at once.
private final class NotesRunning: @unchecked Sendable {
    static let shared = NotesRunning()
    private let lock = NSLock()
    private var stops: [Int: () -> Void] = [:]
    private var next = 0

    func add(_ stop: @escaping () -> Void) -> Int {
        lock.lock()
        defer { lock.unlock() }
        next += 1
        stops[next] = stop
        return next
    }
    func remove(_ one: Int) {
        lock.lock()
        stops[one] = nil
        lock.unlock()
    }
    func end() {
        lock.lock()
        let all = Array(stops.values)
        stops = [:]
        lock.unlock()
        all.forEach { $0() }
    }
}

@_cdecl("stop_session_notes_apple")
public func stopSessionNotes() {
    NotesRunning.shared.end()
}

/// Notes for part of a session, as JSON. The typed answer can't be malformed
/// or run on, which a small model asked for JSON in words often is. `kind` is
/// 0 for a talk, 1 for a lecture and 2 for only the tasks and dates; 3 is a
/// dictated request in its parts, whose instructions say LANG for its language.
@_cdecl("write_session_notes_apple")
public func writeSessionNotes(
    _ systemPrompt: UnsafePointer<CChar>,
    _ transcript: UnsafePointer<CChar>,
    kind: Int32,
    timeoutSeconds: Int32
) -> UnsafeMutablePointer<AppleLLMResponse> {
    let instructions = String(cString: systemPrompt)
    let content = String(cString: transcript)
    let responsePtr = ResponsePointer.allocate(capacity: 1)
    responsePtr.initialize(to: AppleLLMResponse(response: nil, success: 0, error_message: nil))
    guard #available(macOS 26.0, *), SystemLanguageModel.default.availability == .available else {
        responsePtr.pointee.error_message = duplicateCString(
            "Apple Intelligence is not currently available on this device."
        )
        return responsePtr
    }

    final class Box: @unchecked Sendable {
        private let lock = NSLock()
        private var value: Result<String, Error>?
        private var aside = false
        func set(_ new: Result<String, Error>) {
            lock.lock()
            value = new
            lock.unlock()
        }
        func stepAside() {
            lock.lock()
            aside = value == nil
            lock.unlock()
        }
        func steppedAside() -> Bool {
            lock.lock()
            defer { lock.unlock() }
            return aside
        }
        func get() -> Result<String, Error>? {
            lock.lock()
            defer { lock.unlock() }
            return value
        }
    }
    let box = Box()
    let semaphore = DispatchSemaphore(value: 0)
    let task = Task.detached(priority: .userInitiated) {
        defer { semaphore.signal() }
        do {
            let session = LanguageModelSession(
                model: SystemLanguageModel(guardrails: .permissiveContentTransformations),
                instructions: kind == 3
                    ? instructions.replacingOccurrences(of: "LANG", with: languageName(of: content))
                    : instructions
            )
            let options = GenerationOptions(sampling: .greedy, maximumResponseTokens: 1400)
            let json: Data
            if kind == 3 {
                json = try JSONEncoder().encode(
                    try await session.respond(
                        to: "<transcript>\n\(content)\n</transcript>",
                        generating: PromptParts.self, options: options
                    ).content)
            } else if kind == 2 {
                json = try JSONEncoder().encode(
                    try await session.respond(
                        to: content, generating: PlanNotes.self, options: options
                    ).content)
            } else if kind == 1 {
                json = try JSONEncoder().encode(
                    try await session.respond(
                        to: content, generating: LectureNotes.self, options: options
                    ).content)
            } else {
                json = try JSONEncoder().encode(
                    try await session.respond(
                        to: content, generating: TalkNotes.self, options: options
                    ).content)
            }
            box.set(.success(String(decoding: json, as: UTF8.self)))
        } catch {
            // A typed answer runs the strict guardrails whatever the model
            // was made with, and they turn away a lecture on vaccines. The
            // permissive ones, meant for study notes, need a plain answer.
            guard kind != 3, !Task.isCancelled else {
                box.set(.failure(error))
                return
            }
            do {
                let session = LanguageModelSession(
                    model: SystemLanguageModel(guardrails: .permissiveContentTransformations),
                    instructions: instructions + notesShape(kind)
                )
                let answer = try await session.respond(
                    to: content,
                    options: GenerationOptions(sampling: .greedy, maximumResponseTokens: 1400)
                ).content
                box.set(answer.contains("{") ? .success(answer) : .failure(error))
            } catch {
                box.set(.failure(error))
            }
        }
    }
    // A dictated request in its parts is itself what someone waits for.
    var running: Int?
    if kind != 3 {
        running = NotesRunning.shared.add {
            box.stepAside()
            task.cancel()
            semaphore.signal()
        }
    }
    let waited = semaphore.wait(timeout: .now() + .seconds(Int(timeoutSeconds)))
    if let running {
        NotesRunning.shared.remove(running)
    }
    if box.steppedAside() {
        responsePtr.pointee.error_message = duplicateCString("Stepped aside for a dictation.")
        return responsePtr
    }
    if waited == .timedOut {
        task.cancel()
        responsePtr.pointee.error_message = duplicateCString("Apple Intelligence timed out.")
        return responsePtr
    }
    switch box.get() {
    case .success(let json):
        responsePtr.pointee.response = duplicateCString(json)
        responsePtr.pointee.success = 1
    case .failure(let error):
        responsePtr.pointee.error_message = duplicateCString(error.localizedDescription)
    case nil:
        responsePtr.pointee.error_message = duplicateCString("Unknown error")
    }
    return responsePtr
}
