import AppKit
import SwiftUI
import UniformTypeIdentifiers

struct ContentView: View {
    @StateObject private var model = HashModel()
    @State private var showImporter = false
    @State private var expandedAlgorithmGroups: Set<String> = ["SHA-2"]

    var body: some View {
        VStack(spacing: 0) {
            header
            Divider()
            HStack(spacing: 0) {
                sidebar
                    .frame(width: 310)
                    .background(.regularMaterial)
                Divider()
                mainContent
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
        .background(Color(nsColor: .windowBackgroundColor))
        .preferredColorScheme(model.darkMode ? .dark : .light)
        .fileImporter(isPresented: $showImporter, allowedContentTypes: [.data, .item], allowsMultipleSelection: false) { result in
            switch result {
            case .success(let urls): model.fileURL = urls.first; model.mode = .file; model.error = nil
            case .failure(let error): model.error = error.localizedDescription
            }
        }
        .onDrop(of: [UTType.fileURL], isTargeted: nil, perform: acceptDrop)
        .alert("Не вдалося виконати дію", isPresented: Binding(get: { model.error != nil }, set: { if !$0 { model.error = nil } })) {
            Button("Гаразд", role: .cancel) { model.error = nil }
        } message: { Text(model.error ?? "") }
    }

    private var header: some View {
        HStack(spacing: 13) {
            ZStack {
                RoundedRectangle(cornerRadius: 11).fill(LinearGradient(colors: [.blue, .purple], startPoint: .topLeading, endPoint: .bottomTrailing))
                Text("#").font(.system(size: 24, weight: .black, design: .rounded)).foregroundStyle(.white)
            }.frame(width: 38, height: 38)
            VStack(alignment: .leading, spacing: 2) {
                Text("HashLab").font(.system(size: 19, weight: .bold, design: .rounded))
                Text("Калькулятор хешів").font(.caption).foregroundStyle(.secondary)
            }
            Spacer()
            Label("Локальна обробка", systemImage: "lock.shield").font(.caption).foregroundStyle(.secondary)
            Button { model.darkMode.toggle() } label: { Image(systemName: model.darkMode ? "sun.max" : "moon") }
                .buttonStyle(.bordered).help("Перемкнути тему")
        }
        .padding(.horizontal, 22).padding(.vertical, 13)
    }

    private var sidebar: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 18) {
                VStack(alignment: .leading, spacing: 11) {
                    Label("Джерело", systemImage: "square.and.arrow.down").font(.headline)
                    Picker("Режим", selection: $model.mode) {
                        ForEach(SourceMode.allCases, id: \.self) { Text($0.rawValue).tag($0) }
                    }.pickerStyle(.segmented)
                    if model.mode == .text {
                        TextEditor(text: $model.text)
                            .font(.body).scrollContentBackground(.hidden)
                            .frame(minHeight: 135, maxHeight: 185)
                            .padding(7).background(.background, in: RoundedRectangle(cornerRadius: 10))
                            .overlay(alignment: .topLeading) {
                                if model.text.isEmpty { Text("Введіть або вставте текст…").foregroundStyle(.tertiary).padding(.leading, 12).padding(.top, 15).allowsHitTesting(false) }
                            }
                        HStack(spacing: 5) {
                            Text("\(model.text.count) символів · \(model.text.utf8.count) байт UTF-8").font(.caption).foregroundStyle(.secondary)
                            Spacer(minLength: 4)
                            Button("Очистити") { model.text = "" }.buttonStyle(.plain).font(.caption)
                        }
                    } else {
                        Button { showImporter = true } label: {
                            Label(model.fileURL == nil ? "Вибрати файл…" : "Замінити файл…", systemImage: "doc.badge.plus")
                                .frame(maxWidth: .infinity, alignment: .leading)
                        }.buttonStyle(.bordered)
                        if let url = model.fileURL {
                            VStack(alignment: .leading, spacing: 5) {
                                Text(url.lastPathComponent).font(.subheadline.weight(.semibold)).lineLimit(2)
                                Text(url.path).font(.caption2).foregroundStyle(.secondary).lineLimit(3)
                                if let attrs = try? FileManager.default.attributesOfItem(atPath: url.path) {
                                    Text("Розмір: \(ByteCountFormatter.string(fromByteCount: (attrs[.size] as? NSNumber)?.int64Value ?? 0, countStyle: .file))").font(.caption).foregroundStyle(.secondary)
                                    if let date = attrs[.modificationDate] as? Date { Text("Змінено: \(date.formatted(date: .abbreviated, time: .shortened))").font(.caption).foregroundStyle(.secondary) }
                                }
                            }.padding(10).frame(maxWidth: .infinity, alignment: .leading).background(.background, in: RoundedRectangle(cornerRadius: 10))
                        } else {
                            Text("Перетягніть файл у вікно або виберіть його.").font(.caption).foregroundStyle(.secondary).padding(.vertical, 6)
                        }
                    }
                }

                VStack(alignment: .leading, spacing: 10) {
                    HStack {
                        Label("Алгоритми", systemImage: "square.stack.3d.up").font(.headline)
                        Spacer()
                    }
                    HStack(spacing: 10) {
                        Button("Усі") { model.selected = Set(HashAlgorithm.all.map(\.id)) }.buttonStyle(.plain)
                        Button("Жодного") { model.selected.removeAll() }.buttonStyle(.plain)
                    }.font(.caption).foregroundStyle(.tint)
                    TextField("Пошук алгоритму", text: $model.search).textFieldStyle(.roundedBorder)
                    ForEach(HashAlgorithm.groups, id: \.self) { group in
                        let matches = HashAlgorithm.all.filter { $0.group == group && (model.search.isEmpty || $0.name.localizedCaseInsensitiveContains(model.search)) }
                        if !matches.isEmpty {
                            DisclosureGroup(group, isExpanded: Binding(
                                get: { expandedAlgorithmGroups.contains(group) },
                                set: { isExpanded in
                                    if isExpanded { expandedAlgorithmGroups.insert(group) }
                                    else { expandedAlgorithmGroups.remove(group) }
                                }
                            )) {
                                VStack(alignment: .leading, spacing: 5) {
                                    ForEach(matches) { algorithm in
                                        Toggle(isOn: Binding(get: { model.selected.contains(algorithm.id) }, set: { on in
                                            if on { model.selected.insert(algorithm.id) } else { model.selected.remove(algorithm.id) }
                                        })) {
                                            HStack(spacing: 5) {
                                                Text(algorithm.name).font(.subheadline)
                                                if algorithm.insecure { Image(systemName: "exclamationmark.shield.fill").foregroundStyle(.orange).help("Не використовувати для безпекових цілей") }
                                            }
                                        }.toggleStyle(.checkbox)
                                    }
                                }.padding(.leading, 5).padding(.vertical, 4)
                            }.font(.subheadline.weight(.medium))
                        }
                    }
                    if model.selected.contains(12) || model.selected.contains(13) {
                        HStack {
                            Text("SHAKE: байтів виходу").font(.caption)
                            Spacer()
                            Stepper("\(model.shakeLength)", value: $model.shakeLength, in: 1...4096).labelsHidden()
                            Text("\(model.shakeLength)").monospacedDigit().font(.caption)
                        }
                    }
                }

                VStack(alignment: .leading, spacing: 7) {
                    Label("Параметри", systemImage: "slider.horizontal.3").font(.headline)
                    Text("Буфер: \(ByteCountFormatter.string(fromByteCount: Int64(model.bufferSize), countStyle: .memory))").font(.caption)
                    Slider(value: Binding(get: { Double(model.bufferSize) }, set: { model.bufferSize = Int($0) }), in: 4096...16_777_216, step: 4096)
                }

                Button(action: model.calculate) {
                    HStack { if model.isWorking { ProgressView().controlSize(.small) }; Text(model.isWorking ? "Обчислюю…" : "Обчислити хеші"); Spacer(); Image(systemName: "arrow.right") }
                        .font(.system(.body, design: .rounded).weight(.semibold)).padding(.vertical, 4)
                }
                .buttonStyle(.borderedProminent).controlSize(.large).disabled(model.isWorking)
                Text("MD5 і SHA-1 не підходять для безпекових задач.").font(.caption2).foregroundStyle(.secondary)
            }
            .padding(18)
        }
    }

    private var mainContent: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 20) {
                HStack(alignment: .firstTextBaseline) {
                    VStack(alignment: .leading, spacing: 4) {
                        Text("Результати обчислення").font(.system(size: 25, weight: .bold, design: .rounded))
                        Text(model.status).font(.subheadline).foregroundStyle(.secondary)
                    }
                    Spacer()
                    if !model.rows.isEmpty {
                        Button { NSPasteboard.general.clearContents(); NSPasteboard.general.setString(model.rows.map { "\($0.algorithm.name)  \($0.hash)" }.joined(separator: "\n"), forType: .string) } label: { Label("Копіювати всі", systemImage: "doc.on.doc") }.buttonStyle(.bordered)
                        Menu {
                            Button("Експорт TXT…") { saveExport(json: false) }
                            Button("Експорт JSON…") { saveExport(json: true) }
                        } label: { Label("Експорт", systemImage: "square.and.arrow.up") }.buttonStyle(.bordered)
                    }
                }
                if model.rows.isEmpty {
                    ContentUnavailableView("Поки немає результатів", systemImage: "number", description: Text("Введіть текст або виберіть файл, позначте алгоритми та натисніть «Обчислити хеші»."))
                        .frame(maxWidth: .infinity, minHeight: 260)
                } else {
                    LazyVStack(spacing: 10) {
                        ForEach(model.rows) { row in resultCard(row) }
                    }
                }
                verificationCard
                footer
            }
            .padding(24)
        }
    }

    private func resultCard(_ row: HashRow) -> some View {
        VStack(alignment: .leading, spacing: 11) {
            HStack(alignment: .firstTextBaseline) {
                Text(row.algorithm.name).font(.system(.headline, design: .rounded))
                if row.algorithm.insecure { Text("НЕБЕЗПЕЧНИЙ ДЛЯ КРИПТОГРАФІЇ").font(.system(size: 9, weight: .bold)).foregroundStyle(.orange) }
                Spacer()
                Text("\(row.length) байт · \(String(format: "%.3f", row.elapsed)) с").font(.caption).foregroundStyle(.secondary)
                Button { NSPasteboard.general.clearContents(); NSPasteboard.general.setString(row.hash, forType: .string) } label: { Image(systemName: "doc.on.doc") }.buttonStyle(.borderless).help("Копіювати хеш")
            }
            Text(row.hash).font(.system(.callout, design: .monospaced)).textSelection(.enabled).frame(maxWidth: .infinity, alignment: .leading)
        }
        .padding(15).background(.background, in: RoundedRectangle(cornerRadius: 14))
        .overlay(RoundedRectangle(cornerRadius: 14).strokeBorder(Color.primary.opacity(0.07)))
    }

    private var verificationCard: some View {
        VStack(alignment: .leading, spacing: 12) {
            Label("Перевірка хешу", systemImage: "checkmark.shield").font(.headline)
            TextField("Вставте очікуване значення хешу", text: $model.expected).textFieldStyle(.roundedBorder).font(.system(.body, design: .monospaced))
            if let valid = model.verification {
                Label(valid ? "Збіг — значення відповідає першому результату" : "Немає збігу з першим результатом", systemImage: valid ? "checkmark.circle.fill" : "xmark.circle.fill")
                    .font(.subheadline.weight(.medium)).foregroundStyle(valid ? .green : .red)
            } else {
                Text("Порівняння без урахування регістру з першим результатом.").font(.caption).foregroundStyle(.secondary)
            }
        }
        .padding(17).background(.quaternary.opacity(0.45), in: RoundedRectangle(cornerRadius: 15))
    }

    private var footer: some View {
        HStack(spacing: 7) {
            Image(systemName: "lock.fill")
            Text("Усі дані залишаються на цьому Mac. HashLab не надсилає мережевих запитів.")
        }.font(.caption).foregroundStyle(.secondary).padding(.top, 3)
    }

    private func acceptDrop(_ providers: [NSItemProvider]) -> Bool {
        guard let provider = providers.first else { return false }
        _ = provider.loadObject(ofClass: URL.self) { url, _ in
            guard let url else { return }
            Task { @MainActor in model.fileURL = url; model.mode = .file; model.error = nil }
        }
        return true
    }

    private func saveExport(json: Bool) {
        guard let data = json ? model.exportJSON() : model.exportTXT() else { return }
        let panel = NSSavePanel()
        panel.nameFieldStringValue = json ? "hashlab-results.json" : "hashlab-results.txt"
        panel.allowedContentTypes = [json ? .json : .plainText]
        guard panel.runModal() == .OK, let url = panel.url else { return }
        do { try data.write(to: url, options: .atomic) } catch { model.error = error.localizedDescription }
    }
}
