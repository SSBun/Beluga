#!/usr/bin/env swift
import AppKit
import ImageIO
import UniformTypeIdentifiers

/// A local PNG composition for Beluga's dark Git completion scene.
private struct Poster {
    /// The original terminal pixels with empty margins removed.
    let capture: CGImage
    /// Bounds of the terminal content in source pixels, measured from the top left.
    let contentRect: CGRect
    /// Dimensions shared by the screenshot and its matching recording.
    let sourceSize: CGSize
    /// The supplied Beluga app icon.
    let icon: NSImage
    /// The terminal background, sampled in sRGB.
    let background: NSColor
    /// Shared output and analysis color space.
    private static let space = CGColorSpace(name: CGColorSpace.sRGB)

    /// Validates a single, opaque, dark terminal screenshot and finds its foreground.
    init(screenshot: URL, iconURL: URL) throws {
        guard let icon = NSImage(contentsOf: iconURL),
              let source = CGImageSourceCreateWithURL(screenshot as CFURL, nil),
              CGImageSourceGetType(source) as String? == UTType.png.identifier,
              CGImageSourceGetCount(source) == 1,
              let properties = CGImageSourceCopyPropertiesAtIndex(source, 0, nil) as? [CFString: Any],
              let width = properties[kCGImagePropertyPixelWidth] as? Int,
              let height = properties[kCGImagePropertyPixelHeight] as? Int,
              (320...8192).contains(width), (180...8192).contains(height), width * height <= 34_000_000,
              let image = CGImageSourceCreateImageAtIndex(source, 0, nil),
              let space = Self.space,
              let context = CGContext(data: nil, width: width, height: height, bitsPerComponent: 8,
                                      bytesPerRow: width * 4, space: space,
                                      bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue),
              let pixels = context.data?.assumingMemoryBound(to: UInt8.self) else {
            throw CocoaError(.fileReadCorruptFile)
        }
        self.icon = icon
        let bounds = CGRect(x: 0, y: 0, width: width, height: height)
        context.draw(image, in: bounds)
        let red = Int(pixels[0]), green = Int(pixels[1]), blue = Int(pixels[2])
        guard max(red, green, blue) < 90 else { throw CocoaError(.fileReadCorruptFile) }
        background = NSColor(srgbRed: CGFloat(red) / 255, green: CGFloat(green) / 255,
                             blue: CGFloat(blue) / 255, alpha: 1)
        var left = width, right = -1, top = height, bottom = -1
        for y in 0..<height {
            for x in 0..<width {
                let i = (y * width + x) * 4
                guard pixels[i + 3] == 255 else { throw CocoaError(.fileReadCorruptFile) }
                if abs(Int(pixels[i]) - red) > 10 || abs(Int(pixels[i + 1]) - green) > 10 ||
                    abs(Int(pixels[i + 2]) - blue) > 10 {
                    left = min(left, x)
                    top = min(top, y)
                    right = max(right, x)
                    bottom = max(bottom, y)
                }
            }
        }
        guard right - left > 100, bottom - top > 50 else { throw CocoaError(.fileReadCorruptFile) }
        let foreground = CGRect(x: left, y: top, width: right - left + 1, height: bottom - top + 1)
        guard let trimmed = image.cropping(to: foreground.insetBy(dx: -8, dy: -8).intersection(bounds)) else {
            throw CocoaError(.fileReadCorruptFile)
        }
        capture = trimmed
        sourceSize = bounds.size
        contentRect = foreground
    }

    /// Draws layered arcs at the edges of a midnight-to-teal backdrop.
    private func drawSea(in canvas: CGRect) {
        let deep = NSColor(srgbRed: 0.025, green: 0.065, blue: 0.15, alpha: 1)
        let blue = NSColor(srgbRed: 0.04, green: 0.24, blue: 0.40, alpha: 1)
        let aqua = NSColor(srgbRed: 0.13, green: 0.69, blue: 0.74, alpha: 1)
        NSGradient(colors: [deep, blue, aqua])?.draw(in: canvas, angle: -30)
        for step in 0..<32 {
            let t = CGFloat(step) / 31
            let wave = NSBezierPath()
            let w = canvas.width, h = canvas.height
            wave.move(to: CGPoint(x: w * (0.41 + 0.41 * t), y: h * 1.04))
            wave.curve(to: CGPoint(x: w * 1.1, y: h * (0.33 + 0.48 * t)),
                       controlPoint1: CGPoint(x: w * 0.75, y: h * (0.53 + 0.52 * t)),
                       controlPoint2: CGPoint(x: w * 0.84, y: h * (1.12 - 0.27 * t)))
            wave.lineWidth = max(1, w / 1500)
            NSColor.white.withAlphaComponent(0.05 + 0.12 * t).setStroke()
            wave.stroke()
        }
    }

    /// Draws the product frame, optionally leaving its interior ready for live footage.
    private func drawWindow(in context: CGContext, canvas: CGRect, includeStill: Bool, fill: NSColor? = nil) -> CGRect {
        let u = canvas.width / 1600
        drawSea(in: canvas)
        let window = canvas.insetBy(dx: 94 * u, dy: 0)
            .insetBy(dx: 0, dy: 125 * u).offsetBy(dx: 0, dy: -49 * u)
        let titleHeight = 66 * u
        let mask = NSBezierPath(roundedRect: window, xRadius: 24 * u, yRadius: 24 * u)
        context.saveGState()
        context.setShadow(offset: CGSize(width: 0, height: -24 * u), blur: 48 * u,
                          color: NSColor.black.withAlphaComponent(0.46).cgColor)
        (fill ?? background).setFill()
        mask.fill()
        context.restoreGState()
        context.saveGState()
        mask.addClip()
        let bar = CGRect(x: window.minX, y: window.maxY - titleHeight, width: window.width, height: titleHeight)
        NSColor.white.withAlphaComponent(0.065).setFill()
        bar.fill()
        let lights = [0xff6059, 0xffbd44, 0x28c840]
        for (index, rgb) in lights.enumerated() {
            NSColor(srgbRed: CGFloat(rgb >> 16) / 255, green: CGFloat(rgb >> 8 & 255) / 255,
                    blue: CGFloat(rgb & 255) / 255, alpha: 1).setFill()
            let x = bar.minX + (31 + CGFloat(index) * 31) * u
            NSBezierPath(ovalIn: CGRect(x: x, y: bar.midY - 10 * u, width: 20 * u, height: 20 * u)).fill()
        }
        let body = CGRect(x: window.minX, y: window.minY, width: window.width, height: window.height - titleHeight)
        let scale = min(1, (body.width - 96 * u) / CGFloat(capture.width),
                        (body.height - 70 * u) / CGFloat(capture.height))
        let w = (CGFloat(capture.width) * scale).rounded()
        let h = (CGFloat(capture.height) * scale).rounded()
        context.interpolationQuality = .high
        if includeStill {
            context.draw(capture, in: CGRect(x: (body.midX - w / 2).rounded(), y: (body.midY - h / 2).rounded(), width: w, height: h))
        }
        context.restoreGState()
        NSColor.white.withAlphaComponent(0.24).setStroke()
        mask.lineWidth = 1.5 * u
        mask.stroke()
        let center = (canvas.maxY + window.maxY) / 2
        icon.draw(in: CGRect(x: window.minX - 6 * u, y: center - 47 * u, width: 94 * u, height: 94 * u))
        let brand = NSAttributedString(string: "Beluga", attributes: [
            .font: NSFont.systemFont(ofSize: 58 * u, weight: .bold), .foregroundColor: NSColor.white])
        let x = window.minX + 106 * u
        brand.draw(at: CGPoint(x: x, y: center - brand.size().height / 2))
        let label = NSAttributedString(string: "Terminal autocomplete for macOS", attributes: [
            .font: NSFont.systemFont(ofSize: 34 * u, weight: .medium),
            .foregroundColor: NSColor.white.withAlphaComponent(0.91)])
        if includeStill {
            label.draw(at: CGPoint(x: x + brand.size().width + 40 * u, y: center - label.size().height / 2))
        }
        let caption = NSAttributedString(string: "studio  —  zsh", attributes: [
            .font: NSFont.monospacedSystemFont(ofSize: 23 * u, weight: .medium),
            .foregroundColor: NSColor.white.withAlphaComponent(0.77)])
        caption.draw(at: CGPoint(x: bar.midX - caption.size().width / 2, y: bar.midY - caption.size().height / 2))
        return body
    }

    /// Saves one opaque PNG without enlarging the terminal content.
    func save(to url: URL, width: Int, height: Int) throws {
        guard let space = Self.space,
              let context = CGContext(data: nil, width: width, height: height, bitsPerComponent: 8,
                                      bytesPerRow: 0, space: space,
                                      bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue) else {
            throw CocoaError(.fileWriteUnknown)
        }
        NSGraphicsContext.saveGraphicsState()
        defer { NSGraphicsContext.restoreGraphicsState() }
        NSGraphicsContext.current = NSGraphicsContext(cgContext: context, flipped: false)
        let canvas = CGRect(x: 0, y: 0, width: width, height: height)
        _ = drawWindow(in: context, canvas: canvas, includeStill: true)
        guard let image = context.makeImage(),
              let destination = CGImageDestinationCreateWithURL(url as CFURL, UTType.png.identifier as CFString, 1, nil) else {
            throw CocoaError(.fileWriteUnknown)
        }
        CGImageDestinationAddImage(destination, image, nil)
        guard CGImageDestinationFinalize(destination) else { throw CocoaError(.fileWriteUnknown) }
        print("\(url.lastPathComponent)  \(width)×\(height)")
    }
}

// MARK: - Video composition

private extension Poster {
    /// Draws the final brand card over the same background as the terminal.
    func drawOutro(in canvas: CGRect) {
        drawSea(in: canvas)
        icon.draw(in: CGRect(x: 836, y: 594, width: 248, height: 248))
        for (text, size, weight, centerY) in [
            ("Beluga", 112.0, NSFont.Weight.bold, 517.0),
            ("Terminal autocomplete for macOS", 48, .medium, 393),
            ("github.com/SSBun/Beluga", 36, .medium, 250)
        ] {
            let label = NSAttributedString(string: text, attributes: [
                .font: NSFont.systemFont(ofSize: size, weight: weight),
                .foregroundColor: centerY == 250 ? NSColor(srgbRed: 0.61, green: 0.97, blue: 1, alpha: 1) : NSColor.white
            ])
            label.draw(at: CGPoint(x: canvas.midX - label.size().width / 2, y: centerY - label.size().height / 2))
        }
    }

    /// Interpolates the camera with zero velocity at each end of a movement.
    static func ease(_ value: CGFloat) -> CGFloat {
        let t = min(1, max(0, value))
        return t * t * (3 - 2 * t)
    }

    /// Keeps instructions in the heading so the terminal and examples remain visible.
    func drawInstruction(at sourceFrame: Int, scene: String, in context: CGContext) {
        let cues = scene == "npm"
            ? [(0, "npm", "Type a few letters to narrow the list."),
               (112, "↓ ↑", "Compare npm init and npm ci examples."),
               (260, "Esc", "Keep typing without running a command.")]
            : [(0, "git", "See Git commands as you type."),
               (112, "↓ ↑", "Browse commands and preview their usage."),
               (260, "Esc", "Close suggestions and keep your draft.")]
        let cue = cues.lastIndex { $0.0 <= sourceFrame } ?? 0
        let (start, key, message) = cues[cue]
        let fadeIn = cue == 0 ? 1 : Self.ease(CGFloat(sourceFrame - start) / 8)
        let fadeOut = cue + 1 == cues.count ? 1 : Self.ease(CGFloat(cues[cue + 1].0 - sourceFrame) / 8)
        context.saveGState()
        defer { context.restoreGState() }
        context.setAlpha(min(fadeIn, fadeOut))
        let badge = CGRect(x: 510, y: 937, width: 140, height: 78)
        NSColor(srgbRed: 0.63, green: 0.96, blue: 0.98, alpha: 1).setFill()
        NSBezierPath(roundedRect: badge, xRadius: 17, yRadius: 17).fill()
        let shortcut = NSAttributedString(string: key, attributes: [
            .font: NSFont.monospacedSystemFont(ofSize: 43, weight: .bold),
            .foregroundColor: NSColor(srgbRed: 0.03, green: 0.12, blue: 0.2, alpha: 1)])
        shortcut.draw(at: CGPoint(x: badge.midX - shortcut.size().width / 2, y: badge.midY - shortcut.size().height / 2))
        let text = NSAttributedString(string: message, attributes: [
            .font: NSFont.systemFont(ofSize: 48, weight: .semibold), .foregroundColor: NSColor.white])
        text.draw(at: CGPoint(x: badge.maxX + 32, y: badge.midY - text.size().height / 2))
    }

    /// Reads 1080p RGBX frames and streams the composed 60 fps timeline to the encoder.
    func renderFrames(count: Int, scene: String) throws {
        let canvas = CGRect(x: 0, y: 0, width: 1920, height: 1080)
        let layout = CGImageAlphaInfo.noneSkipLast.rawValue
        let stride = 1920 * 4
        let bytes = stride * 1080
        guard sourceSize == canvas.size, (288...480).contains(count), let space = Self.space,
              let context = CGContext(data: nil, width: 1920, height: 1080, bitsPerComponent: 8,
                                      bytesPerRow: stride, space: space, bitmapInfo: layout) else {
            throw CocoaError(.fileReadCorruptFile)
        }
        NSGraphicsContext.saveGraphicsState()
        defer { NSGraphicsContext.restoreGraphicsState() }
        NSGraphicsContext.current = NSGraphicsContext(cgContext: context, flipped: false)
        let input = FileHandle.standardInput
        // Sample the padded upper margin away from compression artifacts at the corner.
        let sample = stride * 96 + 960 * 4
        var first = Data()
        while first.count < sample + 4 {
            guard let part = try input.read(upToCount: sample + 4 - first.count), !part.isEmpty else {
                throw CocoaError(.fileReadCorruptFile)
            }
            first.append(part)
        }
        let fill = NSColor(srgbRed: CGFloat(first[sample]) / 255, green: CGFloat(first[sample + 1]) / 255,
                           blue: CGFloat(first[sample + 2]) / 255, alpha: 1)
        let body = drawWindow(in: context, canvas: canvas, includeStill: false, fill: fill)
        guard let backdrop = context.makeImage() else { throw CocoaError(.fileWriteUnknown) }
        drawOutro(in: canvas)
        guard let outro = context.makeImage() else { throw CocoaError(.fileWriteUnknown) }
        let subject = contentRect.insetBy(dx: -60, dy: -42).intersection(canvas)
        let fullScale = min(1, (body.width - 48) / subject.width, (body.height - 48) / subject.height)
        let sink = FileHandle.standardOutput
        let lead = 66
        let end = lead + count
        let outroStart = end + 108
        var frame: CGImage?
        for index in 0..<(outroStart + 150) {
            try autoreleasepool {
                if index == 0 || (index > lead && index < end) {
                    var data = Data(capacity: bytes)
                    if index == 0 { data.append(first) }
                    while data.count < bytes {
                        guard let part = try input.read(upToCount: bytes - data.count), !part.isEmpty else {
                            throw CocoaError(.fileReadCorruptFile)
                        }
                        data.append(part)
                    }
                    guard let provider = CGDataProvider(data: data as CFData),
                          let decoded = CGImage(width: 1920, height: 1080, bitsPerComponent: 8, bitsPerPixel: 32,
                                                bytesPerRow: stride, space: space, bitmapInfo: CGBitmapInfo(rawValue: layout),
                                                provider: provider, decode: nil, shouldInterpolate: true, intent: .defaultIntent) else {
                        throw CocoaError(.fileReadCorruptFile)
                    }
                    frame = decoded.cropping(to: subject)
                }
                guard let frame else { throw CocoaError(.fileReadCorruptFile) }
                let elapsed = CGFloat(index - lead) / CGFloat(count)
                let zoom = Self.ease((elapsed - 0.06) / 0.30) * (1 - Self.ease((elapsed - 0.72) / 0.23))
                let scale = fullScale * (0.84 + 0.16 * zoom)
                let w = subject.width * scale, h = subject.height * scale
                let x = body.midX - w / 2 - (1 - zoom) * 42
                let y = body.midY - h / 2 + (1 - zoom) * 12
                context.draw(backdrop, in: canvas)
                context.interpolationQuality = .high
                context.draw(frame, in: CGRect(x: x, y: y, width: w, height: h))
                drawInstruction(at: index - lead, scene: scene, in: context)
                if index >= outroStart {
                    context.saveGState()
                    context.setAlpha(Self.ease(CGFloat(index - outroStart) / 32))
                    context.draw(outro, in: canvas)
                    context.restoreGState()
                }
                let fade = min(Self.ease(CGFloat(index) / 22), Self.ease(CGFloat(outroStart + 149 - index) / 22))
                if fade < 1 {
                    context.setFillColor(gray: 0, alpha: 1 - fade)
                    context.fill(canvas)
                }
                guard let buffer = context.data else { throw CocoaError(.fileWriteUnknown) }
                try sink.write(contentsOf: Data(bytesNoCopy: buffer, count: bytes, deallocator: .none))
            }
        }
    }
}

/// Renders still layouts or the video frames requested by the offline exporter.
private func compose() throws {
    let video = CommandLine.arguments.count == 5 && CommandLine.arguments[2] == "--frames"
        && ["git", "npm"].contains(CommandLine.arguments[4])
    guard CommandLine.arguments.count == 2 || video else {
        print("Usage: compose /path/to/completion.png")
        exit(2)
    }
    let source = URL(fileURLWithPath: CommandLine.arguments[1]).standardizedFileURL
    let root = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
    let poster = try Poster(screenshot: source, iconURL: root.appendingPathComponent("src-tauri/icons/icon.png"))
    if video {
        try poster.renderFrames(count: Int(CommandLine.arguments[3]) ?? 0, scene: CommandLine.arguments[4])
        return
    }
    let directory = source.deletingLastPathComponent().appendingPathComponent("posters-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: false)
    try poster.save(to: directory.appendingPathComponent("web.png"), width: 1920, height: 1080)
    try poster.save(to: directory.appendingPathComponent("github.png"), width: 1280, height: 640)
    try poster.save(to: directory.appendingPathComponent("social.png"), width: 1600, height: 1000)
    print(directory.path)
}

do {
    try compose()
} catch {
    FileHandle.standardError.write(Data("Cannot compose the dark terminal PNG: \(error)\n".utf8))
    exit(1)
}
