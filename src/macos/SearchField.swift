import SwiftUI

// Route arrows and Return to the list without interrupting IME composition.
struct SearchField: NSViewRepresentable {
    let prompt: String
    @Binding var text: String
    var autofocus = false
    let move: (Int) -> Void
    let submit: () -> Void

    func makeCoordinator() -> Coordinator { Coordinator(self) }
    func makeNSView(context: Context) -> NSSearchField {
        let field = NSSearchField()
        field.delegate = context.coordinator
        if autofocus { DispatchQueue.main.async { field.window?.makeFirstResponder(field) } }
        return field
    }
    func updateNSView(_ field: NSSearchField, context: Context) {
        context.coordinator.owner = self
        field.placeholderString = prompt
        if field.stringValue != text && (field.currentEditor() as? NSTextView)?.hasMarkedText() != true {
            field.stringValue = text
        }
    }
    final class Coordinator: NSObject, NSSearchFieldDelegate {
        var owner: SearchField
        init(_ owner: SearchField) { self.owner = owner }
        func controlTextDidChange(_ obj: Notification) {
            if let field = obj.object as? NSSearchField { owner.text = field.stringValue }
        }
        func control(_ control: NSControl, textView: NSTextView, doCommandBy selector: Selector) -> Bool {
            if textView.hasMarkedText() { return false }
            switch selector {
            case #selector(NSResponder.moveUp(_:)): owner.move(-1)
            case #selector(NSResponder.moveDown(_:)): owner.move(1)
            case #selector(NSResponder.insertNewline(_:)): owner.submit()
            default: return false
            }
            return true
        }
    }
}
