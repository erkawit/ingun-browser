import AppKit
for id in CommandLine.arguments.dropFirst() {
    print(id, NSWorkspace.shared.urlForApplication(withBundleIdentifier: id)?.path ?? "-", NSWorkspace.shared.urlsForApplications(withBundleIdentifier: id).map { $0.path })
}
