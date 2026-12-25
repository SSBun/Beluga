import AppKit
import SwiftUI
import ScreenCaptureKit
import AVFoundation

private let mint = Color(red: 0.41, green: 0.94, blue: 0.79)

@MainActor
private final class SceneState: ObservableObject {
    @Published var command = ""
    @Published var selected = 0
    @Published var progress = 0.0
}

private struct TerminalScene: View {
    @ObservedObject var state: SceneState

    var body: some View {
        ZStack {
            LinearGradient(colors: [Color(red: 0.05, green: 0.10, blue: 0.22),
                                    Color(red: 0.12, green: 0.34, blue: 0.44)],
                           startPoint: .topLeading, endPoint: .bottomTrailing)
            VStack(alignment: .leading, spacing: 32) {
                HStack(spacing: 16) {
                    Image(systemName: "terminal.fill").foregroundStyle(mint)
                    Text("Beluga").bold()
                    Spacer()
                    Text("01   /   GIT COMPLETION").font(.system(size: 20, weight: .medium, design: .monospaced))
                }.font(.system(size: 36))
                VStack(alignment: .leading, spacing: 0) {
                    HStack(spacing: 12) {
                        ForEach([Color.red, .yellow, .green], id: \.self) { color in
                            Circle().fill(color).frame(width: 17, height: 17)
                        }
                        Spacer()
                        Text("demo  —  zsh").font(.system(size: 21)).foregroundStyle(.secondary)
                    }.padding(26).background(.white.opacity(0.045))
                    HStack(spacing: 0) {
                        Text("~/studio  ❯  ").foregroundStyle(mint)
                        Text(state.command)
                        Rectangle().fill(mint).frame(width: 4, height: 40)
                    }.font(.system(size: 36, design: .monospaced)).padding(48)
                    Spacer()
                }.frame(height: 640).background(Color(red: 0.045, green: 0.067, blue: 0.115))
                    .clipShape(RoundedRectangle(cornerRadius: 28)).shadow(color: .black.opacity(0.3), radius: 36, y: 22)
                HStack {
                    Text("↓   Select         ⇥   Insert         esc   Dismiss")
                    Spacer()
                    Text("PROMOKIT   /   SIMULATED SESSION")
                }.font(.system(size: 19, weight: .medium, design: .monospaced)).foregroundStyle(.white.opacity(0.8))
                GeometryReader { bounds in
                    Capsule().fill(mint).frame(width: bounds.size.width * state.progress)
                }.frame(height: 4).background(.white.opacity(0.12))
            }.frame(width: 1420).foregroundStyle(.white)
        }.frame(width: 1920, height: 1080)
    }
}

private struct Suggestions: View {
    @ObservedObject var state: SceneState
    private let rows = [("checkout", "Switch branches"), ("commit", "Record staged changes"),
                        ("config", "Read or write settings"), ("clone", "Copy a repository")]

    var body: some View {
        VStack(spacing: 5) {
            ForEach(rows.indices, id: \.self) { i in
                HStack(spacing: 20) {
                    Image(systemName: "arrow.triangle.branch").foregroundStyle(mint)
                    Text(rows[i].0).font(.system(size: 29, weight: .medium, design: .monospaced))
                    Spacer()
                    Text(rows[i].1).font(.system(size: 23)).foregroundStyle(.white.opacity(0.8))
                }.padding(.horizontal, 22).frame(height: 68)
                    .background(i == state.selected ? Color.blue.opacity(0.66) : Color.clear,
                                in: RoundedRectangle(cornerRadius: 12))
            }
        }.foregroundStyle(.white).padding(12).frame(width: 740, height: 312)
            .background(Color(red: 0.11, green: 0.15, blue: 0.23), in: RoundedRectangle(cornerRadius: 20))
            .overlay(RoundedRectangle(cornerRadius: 20).strokeBorder(.white.opacity(0.18)))
    }
}

private final class Recorder: NSObject {
    let events: AsyncThrowingStream<Bool, Error>
    private let continuation: AsyncThrowingStream<Bool, Error>.Continuation

    override init() {
        (events, continuation) = AsyncThrowingStream.makeStream()
        super.init()
    }
}

// MARK: - SCRecordingOutputDelegate

extension Recorder: SCRecordingOutputDelegate {
    func recordingOutputDidStartRecording(_ output: SCRecordingOutput) { continuation.yield(true) }
    func recordingOutputDidFinishRecording(_ output: SCRecordingOutput) { continuation.finish() }
    func recordingOutput(_ output: SCRecordingOutput, didFailWithError error: Error) {
        continuation.finish(throwing: error)
    }
}

// MARK: - Capture

@main
private struct Demo {
    @MainActor static func main() {
        let app = NSApplication.shared
        app.setActivationPolicy(.accessory)
        Task { @MainActor in
            do {
                try await run()
                exit(0)
            } catch {
                print("Capture failed: \(error)")
                exit(1)
            }
        }
        DispatchQueue.main.asyncAfter(deadline: .now() + 30) {
            print("Capture timed out.")
            exit(1)
        }
        app.run()
    }

    @MainActor private static func window<V: View>(_ frame: CGRect, _ view: V) -> NSPanel {
        let panel = NSPanel(contentRect: frame, styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
        panel.backgroundColor = .clear
        panel.isOpaque = false
        panel.hasShadow = false
        panel.ignoresMouseEvents = true
        panel.contentView = NSHostingView(rootView: view)
        panel.orderFrontRegardless()
        return panel
    }

    /// Reports IDs and bounds for the local Rex client and the isolated panel, without exposing other titles.
    @MainActor private static func reportWindows() throws {
        guard let rex = Int32(environment["PROMO_REX_PID"] ?? ""),
              NSRunningApplication(processIdentifier: rex)?.bundleIdentifier == "com.superlogical.rex",
              let list = CGWindowListCopyWindowInfo(.optionOnScreenOnly, 0) as? [[String: Any]] else {
            throw CocoaError(.featureUnsupported)
        }
        let beluga = Int32(environment["PROMO_BELUGA_PID"] ?? "")
        var result = [[String: Any]]()
        for entry in list {
            guard let pid = entry["kCGWindowOwnerPID"] as? Int32,
                  let layer = entry["kCGWindowLayer"] as? Int,
                  let id = entry["kCGWindowNumber"] as? Int,
                  let bounds = entry["kCGWindowBounds"] as? [String: Any] else { continue }
            let title = entry["kCGWindowName"] as? String
            if (pid == rex && layer == 0) || (pid == beluga && layer > 0 && title == "Beluga") {
                result.append(["id": id, "bounds": bounds, "rex": pid == rex, "demo": title == demoTitle])
            }
        }
        let front = NSWorkspace.shared.frontmostApplication?.processIdentifier == rex
        let data = try JSONSerialization.data(withJSONObject: ["front": front, "windows": result])
        FileHandle.standardOutput.write(data)
    }

    /// Configuration inherited from the local scenario runner.
    private static let environment = ProcessInfo.processInfo.environment
    /// A unique session suffix distinguishes concurrent Rex windows.
    private static let demoTitle = "PromoKit - promokit-capture" + (environment["PROMO_SUFFIX"] ?? "")

    @MainActor private static func run() async throws {
        guard CGPreflightScreenCaptureAccess() else {
            print("Allow Screen Recording for the launching terminal in System Settings, then retry.")
            throw CocoaError(.fileReadNoPermission)
        }
        let arguments = CommandLine.arguments.dropFirst()
        if arguments.elementsEqual(["--probe"]) {
            try reportWindows()
            return
        }
        let content = try await SCShareableContent.excludingDesktopWindows(true, onScreenWindowsOnly: true)
        if arguments.elementsEqual(["--list"]) {
            for window in content.windows {
                guard let owner = window.owningApplication else { continue }
                if (owner.bundleIdentifier == "com.superlogical.rex" && window.title == "PromoKit - promokit-capture") ||
                    (window.title == "Beluga" && window.windowLayer > 0 && owner.applicationName == "Beluga") {
                    print("\(owner.applicationName) pid=\(owner.processID) id=\(window.windowID) frame=\(window.frame)")
                }
            }
            return
        }
        if !arguments.isEmpty {
            try await captureRex(arguments: Array(arguments), content: content)
            return
        }
        guard let screen = NSScreen.screens.first,
              let display = content.displays.first(where: { $0.displayID == CGMainDisplayID() }) else {
            throw CocoaError(.featureUnsupported)
        }
        let scale = min(1, screen.visibleFrame.width / 1920, screen.visibleFrame.height / 1080)
        let width = floor(1920 * scale / 16) * 16
        let height = width * 9 / 16
        let frame = CGRect(x: floor(screen.visibleFrame.midX - width / 2), y: floor(screen.visibleFrame.midY - height / 2), width: width, height: height)
        let scene = SceneState()
        let zoom = width / 1920
        let terminal = window(frame, TerminalScene(state: scene).scaleEffect(zoom).frame(width: width, height: height))
        let bubble = CGRect(x: frame.minX + 575 * zoom, y: frame.maxY - 742 * zoom, width: 740 * zoom, height: 312 * zoom)
        let panel = window(bubble, Suggestions(state: scene).scaleEffect(zoom).frame(width: bubble.width, height: bubble.height))
        defer { panel.orderOut(nil); terminal.orderOut(nil) }
        try await Task.sleep(for: .milliseconds(350))
        let ids = [terminal.windowNumber, panel.windowNumber]
        let available = try await SCShareableContent.excludingDesktopWindows(true, onScreenWindowsOnly: true)
        let windows = available.windows.filter {
            $0.owningApplication?.processID == getpid() && ids.contains(Int($0.windowID))
        }
        guard windows.count == 2 else { throw CocoaError(.fileReadUnknown) }
        let region = CGRect(x: frame.minX, y: screen.frame.maxY - frame.maxY, width: width, height: height)
        panel.alphaValue = 0
        try await record(windows: windows, on: display, region: region) { time in
            scene.progress = min(1, time / 5)
            scene.command = time >= 3.65 ? "git commit " : String("git co".prefix(max(0, Int((time - 0.3) * 6))))
            scene.selected = time >= 2.3 ? 1 : 0
            panel.alphaValue = time >= 1.5 && time < 3.65 ? 1 : 0
        }
    }

    /// Captures a dedicated Rex session and its visible Beluga panel in global screen coordinates.
    @MainActor private static func captureRex(arguments: [String], content: SCShareableContent) async throws {
        guard arguments.count == 8, arguments[0] == "--rex",
              let terminalID = UInt32(arguments[1]), let panelID = UInt32(arguments[2]),
              let pid = Int32(arguments[3]), pid > 0,
              let terminal = content.windows.first(where: { $0.windowID == terminalID }),
              terminal.owningApplication?.bundleIdentifier == "com.superlogical.rex",
              terminal.title == demoTitle else {
            print("Expected the dedicated PromoKit Rex window. Check its ID and title.")
            throw CocoaError(.userCancelled)
        }
        guard let panel = content.windows.first(where: { $0.windowID == panelID }),
              panel.owningApplication?.processID == pid, panel.title == "Beluga", panel.windowLayer > 0,
              NSRunningApplication(processIdentifier: pid)?.executableURL?.lastPathComponent == "Beluga",
              terminal.owningApplication?.processID != pid else {
            print("Expected a visible floating Beluga panel owned by the specified PID.")
            throw CocoaError(.validationMissingMandatoryProperty)
        }
        let values = arguments.suffix(4).compactMap(Int.init)
        guard values.count == 4, values.allSatisfy({ abs(Double($0)) < 100_000 }),
              values[2] > 0, values[3] > 0, values[2].isMultiple(of: 2), values[3].isMultiple(of: 2) else {
            throw CocoaError(.fileReadInvalidFileName)
        }
        let crop = CGRect(x: values[0], y: values[1], width: values[2], height: values[3])
        guard terminal.frame.contains(crop), crop.contains(panel.frame),
              let display = content.displays.first(where: { $0.frame.contains(crop) }) else {
            print("Keep the capture area inside Rex and the full panel inside the capture area.")
            throw CocoaError(.featureUnsupported)
        }
        let region = crop.offsetBy(dx: -display.frame.minX, dy: -display.frame.minY)
        print("Rex PID \(terminal.owningApplication?.processID ?? 0), Beluga PID \(pid)")
        try await record(windows: [terminal, panel], on: display, region: region) { _ in }
    }

    /// Records the two selected windows and takes a still during the five-second timeline.
    @MainActor private static func record(
        windows: [SCWindow],
        on display: SCDisplay,
        region: CGRect,
        update: (Double) -> Void
    ) async throws {
        let filter = SCContentFilter(display: display, including: windows)
        let config = SCStreamConfiguration()
        config.sourceRect = region
        config.width = Int(region.width * CGFloat(filter.pointPixelScale))
        config.height = Int(region.height * CGFloat(filter.pointPixelScale))
        config.minimumFrameInterval = CMTime(value: 1, timescale: 60)
        config.showsCursor = false
        config.capturesAudio = false
        config.captureMicrophone = false
        let root = environment["PROMO_STAGING"].map { URL(fileURLWithPath: $0) }
            ?? FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent("Movies/PromoKit")
        let folder = root.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        print("\(folder.path)  \(config.width)x\(config.height)  windows=\(windows.map(\.windowID))")
        let settings = SCRecordingOutputConfiguration()
        settings.outputURL = folder.appendingPathComponent("demo.mp4")
        let recorder = Recorder()
        let output = SCRecordingOutput(configuration: settings, delegate: recorder)
        let stream = SCStream(filter: filter, configuration: config, delegate: nil)
        try stream.addRecordingOutput(output)
        try await stream.startCapture()
        var events = recorder.events.makeAsyncIterator()
        guard try await events.next() == true else { throw CocoaError(.fileWriteUnknown) }
        let start = CACurrentMediaTime()
        if environment["PROMO_STAGING"] != nil {
            print("RECORDING \(folder.lastPathComponent)")
            fflush(stdout)
        }
        var snapshot: Task<CGImage, Error>?
        var nextCheck = 0.0
        while true {
            let time = CACurrentMediaTime() - start
            if environment["PROMO_STAGING"] != nil && time >= nextCheck {
                let terminal = windows[0]
                let info = CGWindowListCopyWindowInfo(.optionIncludingWindow, terminal.windowID) as? [[String: Any]]
                guard let entry = info?.first,
                      entry["kCGWindowName"] as? String == demoTitle,
                      entry["kCGWindowIsOnscreen"] as? Bool == true,
                      let bounds = entry["kCGWindowBounds"] as? NSDictionary,
                      CGRect(dictionaryRepresentation: bounds) == terminal.frame,
                      NSWorkspace.shared.frontmostApplication?.processIdentifier == terminal.owningApplication?.processID else {
                    try await stream.stopCapture()
                    print("The demo window changed or lost focus. Discarding capture.")
                    throw CocoaError(.userCancelled)
                }
                nextCheck = time + 0.08
            }
            update(time)
            if time >= 2.9 && snapshot == nil {
                snapshot = Task {
                    try await SCScreenshotManager.captureImage(contentFilter: filter, configuration: config)
                }
            }
            if time >= 5 { break }
            try await Task.sleep(for: .milliseconds(15))
        }
        try await stream.stopCapture()
        while try await events.next() != nil {}
        guard let image = try await snapshot?.value,
              let data = NSBitmapImageRep(cgImage: image).representation(using: .png, properties: [:]) else {
            throw CocoaError(.fileWriteUnknown)
        }
        try data.write(to: folder.appendingPathComponent("completion.png"), options: .atomic)
        print("Saved demo.mp4 and completion.png")
    }
}
