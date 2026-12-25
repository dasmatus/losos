import CoreGraphics

// Prints the id of the LosOS app's largest window, for screencapture -l.
let all = CGWindowListCopyWindowInfo([.optionOnScreenOnly], kCGNullWindowID) as? [[String: Any]] ?? []
var best = (id: 0, area: 0.0)
for window in all where (window[kCGWindowOwnerName as String] as? String ?? "").lowercased().contains("losos") {
    let bounds = window[kCGWindowBounds as String] as? [String: Double] ?? [:]
    let area = (bounds["Width"] ?? 0) * (bounds["Height"] ?? 0)
    if area > best.area { best = (window[kCGWindowNumber as String] as? Int ?? 0, area) }
}
if best.id != 0 { print(best.id) }
