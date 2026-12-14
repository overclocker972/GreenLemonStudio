// Copyright (C) 2026 overclocker972
// SPDX-License-Identifier: GPL-3.0-or-later
// This file is part of Lemon Studio: https://github.com/ItsAlphaNeon/Lemon-Studio
//
// glstudio-apple-ai: GreenLemonStudio's bridge to Apple's on-device model (Apple Intelligence, FoundationModels).
// Nothing leaves the Mac. The app runs it as a child process, on a thread of its own, never on the audio thread.
//
//   glstudio-apple-ai --check        prints {"status":"available"} or {"status":"<reason>"}
//   glstudio-apple-ai < request.json prints {"json":"<the model's answer>"} ({"text":...} for "text") or {"error":"<code>","detail":"..."}
//
// request.json: {"instructions": String, "prompt": String, "format": "sketch" | "notes" | "text", "parts": [String]}
// "sketch" asks for a musical outline (key, chord degrees, drum steps, a melodic motif) that the app turns into notes;
// "notes" asks for the notes themselves (the modes that rework the user's pattern); "text" asks for a plain answer in
// words (project analysis, questions about the app). Exit codes: 2 bad input,
// 3 model unavailable, 4 generation failed.

import Foundation
import FoundationModels

typealias Schema = DynamicGenerationSchema

func intSchema(_ range: ClosedRange<Int>) -> Schema {
    Schema(type: Int.self, guides: [.range(range)])
}

func notesSchema() throws -> GenerationSchema {
    let note = Schema(name: "Note", properties: [
        .init(name: "start", description: "In 16th-note steps from the pattern start", schema: .init(type: Double.self)),
        .init(name: "length", description: "In 16th-note steps", schema: .init(type: Double.self)),
        .init(name: "key", description: "MIDI key, 0-127, 60 = middle C", schema: intSchema(0...127)),
        .init(name: "velocity", description: "1-127", schema: intSchema(1...127)),
    ])
    let track = Schema(name: "Track", properties: [
        .init(name: "role", schema: .init(name: "Role", anyOf: ["kick", "snare", "hat", "clap", "perc", "bass", "808", "chords", "melody", "lead"])),
        .init(name: "notes", schema: .init(arrayOf: .init(referenceTo: "Note"))),
    ])
    let pattern = Schema(name: "Pattern", properties: [
        .init(name: "name", description: "A short name for the pattern", schema: .init(type: String.self)),
        .init(name: "tracks", schema: .init(arrayOf: .init(referenceTo: "Track"))),
    ])
    return try GenerationSchema(root: pattern, dependencies: [note, track])
}

func sketchSchema(parts: [String]) throws -> GenerationSchema {
    var props: [Schema.Property] = [
        .init(name: "name", description: "A short, evocative name for the pattern", schema: .init(type: String.self)),
        .init(name: "tonic", description: "The key's tonic", schema: .init(name: "Tonic", anyOf: ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"])),
        .init(name: "scale", schema: .init(name: "Scale", anyOf: ["minor", "major"])),
    ]
    var deps: [Schema] = []
    if parts.contains("drums") {
        deps.append(Schema(name: "DrumPart", properties: [
            .init(name: "role", schema: .init(name: "DrumRole", anyOf: ["kick", "snare", "clap", "hat", "perc"])),
            .init(name: "hits", description: "The 16th-note steps (0-15) of one bar where it plays; the bar repeats", schema: .init(arrayOf: intSchema(0...15), minimumElements: 1, maximumElements: 16)),
        ]))
        props.append(.init(name: "drums", description: "One entry per drum sound", schema: .init(arrayOf: .init(referenceTo: "DrumPart"), minimumElements: 2, maximumElements: 5)))
    }
    if parts.contains("chords") {
        props.append(.init(name: "chords", description: "The chord of each bar, as a scale degree: 1 = tonic chord, 4 = fourth degree…", schema: .init(arrayOf: intSchema(1...7), minimumElements: 1, maximumElements: 16)))
    }
    if parts.contains("bass") {
        props.append(.init(name: "bass_role", description: "bass, or 808 for a long trap sub bass", schema: .init(name: "BassRole", anyOf: ["bass", "808"])))
        props.append(.init(name: "bass_hits", description: "The 16th-note steps (0-15) of each bar where the bass plays the chord's root: 2 to 6 hits", schema: .init(arrayOf: intSchema(0...15), minimumElements: 1, maximumElements: 8)))
    }
    if parts.contains("melody") {
        deps.append(Schema(name: "MotifNote", properties: [
            .init(name: "step", description: "Start in the bar, 16th-note steps 0-15", schema: intSchema(0...15)),
            .init(name: "length", description: "In 16th-note steps", schema: intSchema(1...8)),
            .init(name: "degree", description: "Scale degree, 1-7; 8 is the tonic an octave up", schema: intSchema(1...8)),
        ]))
        props.append(.init(name: "motif", description: "A one-bar melodic motif, in time order, with at least one rest; the app repeats it over the chords", schema: .init(arrayOf: .init(referenceTo: "MotifNote"), minimumElements: 3, maximumElements: 8)))
    }
    return try GenerationSchema(root: Schema(name: "Sketch", properties: props), dependencies: deps)
}

struct Input: Decodable {
    let instructions: String
    let prompt: String
    let format: String?
    let parts: [String]?
}

func out(_ d: [String: String]) {
    if let data = try? JSONSerialization.data(withJSONObject: d) {
        FileHandle.standardOutput.write(data)
    }
}

let model = SystemLanguageModel.default

if CommandLine.arguments.contains("--check") {
    switch model.availability {
    case .available: out(["status": "available"])
    case .unavailable(let reason): out(["status": "\(reason)"])
    }
    exit(0)
}

let raw = FileHandle.standardInput.readDataToEndOfFile()
guard let input = try? JSONDecoder().decode(Input.self, from: raw) else {
    out(["error": "input"])
    exit(2)
}
if case .unavailable(let reason) = model.availability {
    out(["error": "unavailable", "detail": "\(reason)"])
    exit(3)
}
do {
    // A plain answer in words (project analysis, questions about the app): no schema.
    if input.format == "text" {
        let session = LanguageModelSession(instructions: input.instructions)
        let response = try await session.respond(to: input.prompt)
        out(["text": response.content])
        exit(0)
    }
    let schema = input.format == "notes" ? try notesSchema() : try sketchSchema(parts: input.parts ?? ["drums", "chords", "bass", "melody"])
    let session = LanguageModelSession(instructions: input.instructions)
    let response = try await session.respond(to: input.prompt, schema: schema)
    out(["json": response.content.jsonString])
} catch {
    out(["error": "generation", "detail": "\(error)"])
    exit(4)
}
