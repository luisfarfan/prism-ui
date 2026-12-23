// Prints the id of the frontmost on-screen window of a process, for
// `screencapture -l`. Usage: swift window-id.swift <pid>
import CoreGraphics
import Foundation

guard CommandLine.arguments.count > 1, let pid = Int(CommandLine.arguments[1]) else {
    FileHandle.standardError.write("usage: window-id.swift <pid>\n".data(using: .utf8)!)
    exit(2)
}
let windows =
    CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID)
    as? [[String: Any]] ?? []
// The list is front to back: the first ordinary window is the app's own,
// in front of the backdrop it opened behind itself.
var found: Int? = nil
for window in windows {
    guard window[kCGWindowOwnerPID as String] as? Int == pid,
        window[kCGWindowLayer as String] as? Int == 0,
        let id = window[kCGWindowNumber as String] as? Int
    else { continue }
    found = id
    break
}
guard let found else { exit(1) }
print(found)
