import Foundation
import SwiftUI
import UniformTypeIdentifiers

struct HashAlgorithm: Identifiable, Hashable, Sendable {
    let id: Int
    let name: String
    let group: String
    let insecure: Bool
    let shake: Bool

    static let all: [HashAlgorithm] = [
        .init(id: 0, name: "MD5", group: "MD", insecure: true, shake: false),
        .init(id: 1, name: "SHA-1", group: "SHA-1", insecure: true, shake: false),
        .init(id: 2, name: "SHA-224", group: "SHA-2", insecure: false, shake: false),
        .init(id: 3, name: "SHA-256", group: "SHA-2", insecure: false, shake: false),
        .init(id: 4, name: "SHA-384", group: "SHA-2", insecure: false, shake: false),
        .init(id: 5, name: "SHA-512", group: "SHA-2", insecure: false, shake: false),
        .init(id: 6, name: "SHA3-224", group: "SHA-3", insecure: false, shake: false),
        .init(id: 7, name: "SHA3-256", group: "SHA-3", insecure: false, shake: false),
        .init(id: 8, name: "SHA3-384", group: "SHA-3", insecure: false, shake: false),
        .init(id: 9, name: "SHA3-512", group: "SHA-3", insecure: false, shake: false),
        .init(id: 10, name: "BLAKE2b-512", group: "BLAKE2", insecure: false, shake: false),
        .init(id: 11, name: "BLAKE2s-256", group: "BLAKE2", insecure: false, shake: false),
        .init(id: 12, name: "SHAKE-128", group: "SHAKE", insecure: false, shake: true),
        .init(id: 13, name: "SHAKE-256", group: "SHAKE", insecure: false, shake: true),
        .init(id: 14, name: "CRC32", group: "Контрольні суми", insecure: false, shake: false),
        .init(id: 15, name: "Adler-32", group: "Контрольні суми", insecure: false, shake: false)
    ]
    static let groups = ["MD", "SHA-1", "SHA-2", "SHA-3", "BLAKE2", "SHAKE", "Контрольні суми"]
}

struct HashRow: Identifiable, Sendable {
    let id = UUID()
    let algorithm: HashAlgorithm
    let hash: String
    let elapsed: Double
    var length: Int { hash.count / 2 }
}

enum SourceMode: String, CaseIterable, Sendable { case text = "Текст"; case file = "Файл" }

@MainActor
final class HashModel: ObservableObject {
    @Published var mode: SourceMode = .text
    @Published var text = ""
    @Published var fileURL: URL?
    @Published var selected: Set<Int> = [3]
    @Published var search = ""
    @Published var shakeLength = 32
    @Published var bufferSize = 1_048_576
    @Published var rows: [HashRow] = []
    @Published var expected = ""
    @Published var isWorking = false
    @Published var status = "Готово"
    @Published var error: String?
    @Published var darkMode = false

    var selectedAlgorithms: [HashAlgorithm] { HashAlgorithm.all.filter { selected.contains($0.id) } }
    var verification: Bool? {
        guard let expected = expected.trimmingCharacters(in: .whitespacesAndNewlines).nilIfEmpty,
              let first = rows.first else { return nil }
        let lhs = Array(expected.lowercased().utf8), rhs = Array(first.hash.lowercased().utf8)
        guard lhs.count == rhs.count else { return false }
        var diff: UInt8 = 0
        for (a, b) in zip(lhs, rhs) { diff |= a ^ b }
        return diff == 0
    }

    func calculate() {
        guard !selected.isEmpty else { error = "Виберіть хоча б один алгоритм."; return }
        guard mode == .text || fileURL != nil else { error = "Виберіть файл для обчислення."; return }
        let algorithms = selectedAlgorithms, sourceText = text, sourceURL = fileURL
        let shake = shakeLength, buffer = bufferSize, isFile = mode == .file
        error = nil; rows = []; isWorking = true; status = "Обчислення…"
        Task { [weak self] in
            let result = await Task.detached(priority: .userInitiated) { () -> ([HashRow]?, String?) in
                var calculated: [HashRow] = []
                do {
                    for algorithm in algorithms {
                        let start = Date.timeIntervalSinceReferenceDate
                        let value: String
                        if let url = sourceURL, isFile {
                            value = try Self.hashFile(url, algorithm: algorithm, shake: shake, buffer: buffer)
                        } else {
                            value = try Self.hashBytes(Data(sourceText.utf8), algorithm: algorithm, shake: shake, buffer: buffer)
                        }
                        calculated.append(HashRow(algorithm: algorithm, hash: value, elapsed: Date.timeIntervalSinceReferenceDate - start))
                    }
                    return (calculated, nil)
                } catch {
                    return (nil, error.localizedDescription)
                }
            }.value
            guard let self else { return }
            if let rows = result.0 { self.rows = rows; self.isWorking = false; self.status = "Готово" }
            else { self.isWorking = false; self.status = "Помилка"; self.error = result.1 ?? "Невідома помилка" }
        }
    }

    nonisolated private static func hashBytes(_ data: Data, algorithm: HashAlgorithm, shake: Int, buffer: Int) throws -> String {
        var output = [CChar](repeating: 0, count: 8193)
        let code = data.withUnsafeBytes { raw in
            hashlab_hash_bytes(raw.bindMemory(to: UInt8.self).baseAddress, data.count, UInt32(algorithm.id), shake, buffer, &output, output.count)
        }
        return try decode(code, output)
    }

    nonisolated private static func hashFile(_ url: URL, algorithm: HashAlgorithm, shake: Int, buffer: Int) throws -> String {
        var output = [CChar](repeating: 0, count: 8193)
        let code = url.path.withCString { path in
            hashlab_hash_file(path, UInt32(algorithm.id), shake, buffer, &output, output.count)
        }
        return try decode(code, output)
    }

    nonisolated private static func decode(_ code: Int32, _ output: [CChar]) throws -> String {
        guard code >= 0 else {
            let message = output.withUnsafeBufferPointer { pointer in String(cString: pointer.baseAddress!) }
            throw NSError(domain: "HashLab", code: Int(code), userInfo: [NSLocalizedDescriptionKey: message])
        }
        return output.withUnsafeBufferPointer { String(cString: $0.baseAddress!) }
    }

    func exportJSON() -> Data? {
        let values: [[String: Any]] = rows.map { ["algorithm": $0.algorithm.name, "hash": $0.hash, "length_bytes": $0.length, "processing_time_seconds": $0.elapsed] }
        return try? JSONSerialization.data(withJSONObject: values, options: [.prettyPrinted, .sortedKeys])
    }
    func exportTXT() -> Data? {
        Data(rows.map { "\($0.algorithm.name)\n\($0.hash)\nДовжина: \($0.length) байт\nЧас: \(String(format: "%.3f", $0.elapsed)) с" }.joined(separator: "\n\n").utf8)
    }
}

private extension String { var nilIfEmpty: String? { isEmpty ? nil : self } }
