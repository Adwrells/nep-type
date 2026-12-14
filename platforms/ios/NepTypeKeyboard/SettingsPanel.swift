import UIKit

/// The keyboard's own settings, the same size as the keyboard. Every choice applies at once
/// and the panel stays open until it is closed, so more than one can be changed.
final class SettingsPanel: UIView {
    enum Haptics { case on, off, needsFullAccess, unavailable }

    var onPress: () -> Void = {}
    var onLanguage: (TypingLanguage) -> Void = { _ in }
    var onHaptics: (Bool) -> Void = { _ in }
    var onKeyPreview: (Bool) -> Void = { _ in }
    var onClose: () -> Void = {}

    private var language: TypingLanguage
    private var modes: [(language: TypingLanguage, button: UIButton)] = []

    init(barHeight: CGFloat, language: TypingLanguage, haptics: Haptics, keyPreview: Bool) {
        self.language = language
        super.init(frame: .zero)
        backgroundColor = KeyboardColors.background
        accessibilityIdentifier = "keyboard-settings"

        let title = label("Keyboard settings", size: 16, color: KeyboardColors.text)
        title.accessibilityTraits = .header
        // Close sits where the gear was, so the same spot opens and closes the panel.
        let close = UIButton(type: .custom)
        close.setImage(UIImage(systemName: "xmark"), for: .normal)
        close.setPreferredSymbolConfiguration(.init(pointSize: 16, weight: .medium), forImageIn: .normal)
        close.tintColor = KeyboardColors.secondaryText
        close.accessibilityLabel = "Close settings"
        close.addTarget(self, action: #selector(pressed), for: .touchDown)
        close.addAction(UIAction { [weak self] _ in self?.onClose() }, for: .touchUpInside)

        let content = UIStackView(arrangedSubviews: [label("Typing mode", size: 13, color: KeyboardColors.secondaryText), modePicker()])
        content.axis = .vertical
        content.spacing = 6
        if haptics != .unavailable {
            content.setCustomSpacing(12, after: content.arrangedSubviews[1])
            content.addArrangedSubview(hapticsRow(haptics))
        }
        // iPads draw no preview, so the switch would do nothing there.
        if UIDevice.current.userInterfaceIdiom == .phone {
            let above = haptics == .unavailable ? content.arrangedSubviews[1] : content.arrangedSubviews[2]
            content.setCustomSpacing(12, after: above)
            content.addArrangedSubview(previewRow(keyPreview))
        }
        let scroll = UIScrollView()
        scroll.contentInsetAdjustmentBehavior = .never
        for view in [title, close, scroll] { view.translatesAutoresizingMaskIntoConstraints = false; addSubview(view) }
        content.translatesAutoresizingMaskIntoConstraints = false
        scroll.addSubview(content)
        let fill = content.widthAnchor.constraint(equalTo: scroll.frameLayoutGuide.widthAnchor, constant: -24)
        fill.priority = .defaultHigh
        NSLayoutConstraint.activate([
            title.centerXAnchor.constraint(equalTo: centerXAnchor),
            title.topAnchor.constraint(equalTo: topAnchor),
            title.heightAnchor.constraint(equalToConstant: barHeight),
            close.trailingAnchor.constraint(equalTo: trailingAnchor, constant: -6.5),
            close.topAnchor.constraint(equalTo: topAnchor),
            close.widthAnchor.constraint(equalToConstant: 44),
            close.heightAnchor.constraint(equalToConstant: barHeight),
            scroll.topAnchor.constraint(equalTo: topAnchor, constant: barHeight),
            scroll.leadingAnchor.constraint(equalTo: leadingAnchor),
            scroll.trailingAnchor.constraint(equalTo: trailingAnchor),
            scroll.bottomAnchor.constraint(equalTo: bottomAnchor),
            content.topAnchor.constraint(equalTo: scroll.contentLayoutGuide.topAnchor, constant: 4),
            content.bottomAnchor.constraint(equalTo: scroll.contentLayoutGuide.bottomAnchor, constant: -8),
            content.centerXAnchor.constraint(equalTo: scroll.frameLayoutGuide.centerXAnchor),
            content.widthAnchor.constraint(lessThanOrEqualToConstant: 480),
            fill
        ])
    }
    required init?(coder: NSCoder) { fatalError("init(coder:) has not been implemented") }

    private func label(_ text: String, size: CGFloat, color: UIColor) -> UILabel {
        let label = UILabel()
        label.text = text
        label.font = .systemFont(ofSize: size)
        label.textColor = color
        label.numberOfLines = 0
        return label
    }

    private func modePicker() -> UIView {
        let row = UIStackView()
        row.distribution = .fillEqually
        row.backgroundColor = KeyboardColors.settingsTrack
        row.layer.cornerRadius = 10
        row.isLayoutMarginsRelativeArrangement = true
        row.directionalLayoutMargins = .init(top: 3, leading: 3, bottom: 3, trailing: 3)
        row.heightAnchor.constraint(equalToConstant: 44).isActive = true
        for mode in [TypingLanguage.english, .nepali, .allNepali] {
            let button = UIButton(type: .custom)
            button.setTitle(KeyboardViewController.modeName(mode), for: .normal)
            button.setTitleColor(KeyboardColors.text, for: .normal)
            button.titleLabel?.adjustsFontSizeToFitWidth = true
            button.layer.cornerRadius = 8
            button.addTarget(self, action: #selector(pressed), for: .touchDown)
            button.addAction(UIAction { [weak self] _ in self?.choose(mode) }, for: .touchUpInside)
            modes.append((mode, button))
            row.addArrangedSubview(button)
        }
        showMode()
        return row
    }
    private func choose(_ mode: TypingLanguage) {
        guard mode != language else { return }
        language = mode
        showMode()
        onLanguage(mode)
    }
    private func showMode() {
        for (mode, button) in modes {
            let on = mode == language
            button.backgroundColor = on ? KeyboardColors.popup : .clear
            button.titleLabel?.font = .systemFont(ofSize: 14, weight: on ? .medium : .regular)
            button.accessibilityTraits = on ? [.button, .selected] : .button
        }
    }

    private func hapticsRow(_ haptics: Haptics) -> UIView {
        let name = label("Haptic feedback", size: 16, color: KeyboardColors.text)
        let words = UIStackView(arrangedSubviews: [name])
        words.axis = .vertical
        words.spacing = 2
        let row = UIStackView(arrangedSubviews: [words])
        row.alignment = .center
        row.spacing = 12
        row.backgroundColor = KeyboardColors.key
        row.layer.cornerRadius = 10
        row.isLayoutMarginsRelativeArrangement = true
        row.directionalLayoutMargins = .init(top: 8, leading: 14, bottom: 8, trailing: 14)
        row.heightAnchor.constraint(greaterThanOrEqualToConstant: 48).isActive = true
        if haptics == .needsFullAccess {
            // A switch here would do nothing: iOS blocks haptics until Full Access is allowed.
            words.addArrangedSubview(label("Needs Full Access. Turn it on in the NepType app's settings.", size: 13, color: KeyboardColors.secondaryText))
        } else {
            let toggle = UISwitch()
            toggle.isOn = haptics == .on
            toggle.accessibilityLabel = "Haptic feedback"
            toggle.accessibilityIdentifier = "keyboard-haptics"
            toggle.addAction(UIAction { [weak self, weak toggle] _ in self?.onHaptics(toggle?.isOn == true) }, for: .valueChanged)
            name.isAccessibilityElement = false
            row.addArrangedSubview(toggle)
        }
        return row
    }

    private func previewRow(_ preview: Bool) -> UIView {
        let name = label("Key preview", size: 16, color: KeyboardColors.text)
        let row = UIStackView(arrangedSubviews: [name])
        row.alignment = .center
        row.backgroundColor = KeyboardColors.key
        row.layer.cornerRadius = 10
        row.isLayoutMarginsRelativeArrangement = true
        row.directionalLayoutMargins = .init(top: 8, leading: 14, bottom: 8, trailing: 14)
        row.heightAnchor.constraint(greaterThanOrEqualToConstant: 48).isActive = true
        let toggle = UISwitch()
        toggle.isOn = preview
        toggle.accessibilityLabel = "Key preview"
        toggle.accessibilityIdentifier = "keyboard-key-preview"
        toggle.addAction(UIAction { [weak self, weak toggle] _ in self?.onKeyPreview(toggle?.isOn == true) }, for: .valueChanged)
        name.isAccessibilityElement = false
        row.addArrangedSubview(toggle)
        return row
    }

    @objc private func pressed() { onPress() }
}
