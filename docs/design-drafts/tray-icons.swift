import AppKit
// Kalima tray glyphs. Mark units: viewBox 72x60, y down (same as KalimaMark.tsx).
func rr(_ x: CGFloat,_ y: CGFloat,_ w: CGFloat,_ h: CGFloat,_ r: CGFloat) -> NSBezierPath { NSBezierPath(roundedRect: NSRect(x:x,y:y,width:w,height:h), xRadius:r, yRadius:r) }
func diamond(_ cx: CGFloat,_ cy: CGFloat,_ s: CGFloat) -> NSBezierPath { let p = rr(cx-s/2, cy-s/2, s, s, 2); var t = AffineTransform(translationByX: cx, byY: cy); t.rotate(byDegrees: 45); t.translate(x: -cx, y: -cy); p.transform(using: t); return p }
enum St { case idle, recording, working, attention }
let bars: [(CGFloat,CGFloat,CGFloat)] = [(5,30,22),(22,26,30),(39,26,30),(56,30,22)]
func draw(_ st: St, px: CGFloat, color: NSColor) {
  let ctx = NSGraphicsContext.current!.cgContext
  // fit 72x60 units into px square, centred, small margin
  let k = px * 0.92 / 72.0
  ctx.translateBy(x: (px - 72*k)/2, y: px - (px - 60*k)/2); ctx.scaleBy(x: k, y: -k)
  color.setFill(); color.setStroke()
  switch st {
  case .idle:
    for b in bars { rr(b.0,b.1,11,b.2,5.5).fill() }
    diamond(28,8,12).fill(); diamond(44,8,12).fill()
  case .recording: // bars stand tall: listening
    for (i,b) in bars.enumerated() { let h: CGFloat = (i==1||i==2) ? 52 : 36; rr(b.0, 56-h, 11, h, 5.5).fill() }
  case .working:   // the bar's working capsule with short bars inside
    let p = rr(4.5, 17.5, 63, 31, 15.5); p.lineWidth = 5; p.stroke()
    for x in [19.0, 30.0, 41.0, 52.0] as [CGFloat] { rr(x - 3, 27, 6, 12, 3).fill() }
  case .attention:
    for b in bars.prefix(3) { rr(b.0,b.1,11,b.2,5.5).fill() }
    diamond(28,8,12).fill(); diamond(44,8,12).fill()
    rr(57, 22, 9, 22, 4.5).fill(); rr(57, 48, 9, 9, 4.5).fill()
  }
}
func write(_ st: St, _ color: NSColor, _ name: String, px: Int = 64) {
  let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: px, pixelsHigh: px, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
  NSGraphicsContext.saveGraphicsState(); NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
  draw(st, px: CGFloat(px), color: color)
  NSGraphicsContext.restoreGraphicsState()
  try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: name))
}
let white = NSColor(srgbRed: 1, green: 1, blue: 1, alpha: 1)
let black = NSColor(srgbRed: 0, green: 0, blue: 0, alpha: 1)
let accent = NSColor(srgbRed: 10/255, green: 132/255, blue: 1, alpha: 1) // --accent (dark) #0A84FF
for (st, n) in [(St.idle, "idle"), (.recording, "recording"), (.working, "transcribing"), (.attention, "idle_warning")] {
  write(st, white, "tray_\(n).png"); write(st, black, "tray_\(n)_dark.png")
}
write(.idle, accent, "handy.png"); write(.attention, accent, "handy_warning.png")
write(.recording, accent, "recording.png"); write(.working, accent, "transcribing.png")
