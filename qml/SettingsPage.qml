import QtQuick
import QtQuick.Controls
import QtQuick.Dialogs as NativeDialogs
import QtQuick.Layouts

Item {
    id: page
    required property var shell
    readonly property var backend: shell.backend
    readonly property var languages: ["zh-CN", "en", "zh-TW"]
    property string pageTitle: page.shell.trKey("navigation.settings")

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 12
        spacing: 16
        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.margins: 8
            radius: 8
            color: page.shell.surfaceColor
            border.color: page.shell.outlineColor
            ScrollView {
                id: scroll
                anchors.fill: parent
                anchors.margins: 18
                contentWidth: availableWidth
                clip: true
                ColumnLayout {
                    width: scroll.availableWidth
                    spacing: 10
                    Label { text: page.shell.trKey("preferences.language") }
                    ComboBox {
                        model: [page.shell.trKey("language.zh_CN"), page.shell.trKey("language.en"), page.shell.trKey("language.zh_TW")]
                        currentIndex: page.languages.indexOf(page.backend.language)
                        onActivated: index => page.backend.select_language(page.languages[index])
                    }
                    Label {
                        text: page.shell.trKey("preferences.appearance")
                        font.weight: Font.DemiBold
                        Layout.topMargin: 12
                    }
                    RowLayout {
                        Repeater {
                            model: ["theme.system", "theme.light", "theme.dark"]
                            ActionButton {
                                required property int index
                                required property string modelData
                                text: page.shell.trKey(modelData)
                                selected: index === page.backend.theme
                                onClicked: page.backend.select_theme(index)
                            }
                        }
                    }
                    CheckBox {
                        text: page.shell.trKey("preferences.transitions")
                        checked: page.backend.animations
                        onToggled: page.backend.toggle_animations(checked)
                    }
                    CheckBox {
                        text: page.shell.trKey("preferences.auto_open_log")
                        checked: page.backend.auto_open_log
                        onToggled: page.backend.toggle_auto_open_log(checked)
                    }
                    Label { text: page.shell.trKey("preferences.background") }
                    RowLayout {
                        ActionButton { text: page.shell.trKey("preferences.choose_image"); onClicked: imageDialog.open() }
                        ActionButton {
                            text: page.shell.trKey("preferences.restore_image")
                            enabled: page.backend.background.length > 0
                            onClicked: page.backend.restore_background()
                        }
                    }
                    Label {
                        text: page.shell.trKey("preferences.android")
                        font.weight: Font.DemiBold
                        Layout.topMargin: 12
                    }
                    Label { text: page.shell.trKey("preferences.android_sdk") }
                    RowLayout {
                        Layout.fillWidth: true
                        TextField {
                            Layout.fillWidth: true
                            text: page.backend.sdk_path
                            selectByMouse: true
                            onEditingFinished: page.backend.change_sdk_path(text)
                        }
                        ActionButton { text: page.shell.trKey("button.browse_menu"); onClicked: sdkDialog.open() }
                    }
                    ActionButton {
                        text: page.shell.trKey("preferences.reset")
                        destructive: true
                        Layout.topMargin: 14
                        onClicked: page.shell.confirmAction(text, page.shell.trKey("dialog.reset_preferences"),
                                                            () => page.backend.reset_preferences())
                    }
                }
            }
        }
    }
    NativeDialogs.FileDialog {
        id: imageDialog
        title: page.shell.trKey("dialog.background")
        nameFilters: [page.shell.trKey("dialog.image_filter")]
        onAccepted: page.backend.choose_background(selectedFile)
    }
    NativeDialogs.FolderDialog {
        id: sdkDialog
        title: page.shell.trKey("dialog.android_sdk")
        onAccepted: page.backend.set_sdk_folder(selectedFolder)
    }
}
