import QtQuick
import QtQuick.Controls
import QtQuick.Dialogs as NativeDialogs
import QtQuick.Layouts

Item {
    id: page
    required property var shell
    readonly property var backend: shell.backend
    property int section: 0

    RowLayout {
        anchors.fill: parent
        spacing: 0
        Sidebar {
            Layout.fillHeight: true
            Layout.preferredWidth: 220
            backdrop: page.shell.backdrop
            dark: page.shell.isDark
            fluent: page.shell.fluentStyle
            wallpaper: page.shell.wallpaperSource
            Item { Layout.preferredHeight: 55 }
            Repeater {
                model: ["section.general", "section.playlists", "section.logs"]
                ActionButton {
                    required property string modelData
                    required property int index
                    text: page.shell.trKey(modelData)
                    Layout.fillWidth: true
                    quiet: true
                    alignLeft: true
                    selected: page.section === index
                    onClicked: {
                        if (page.section !== index && page.backend.animations)
                            sectionFade.restart()
                        page.section = index
                        if (index === 2)
                            page.backend.refresh_history()
                    }
                }
            }
            Item { Layout.fillHeight: true }
            ActionButton {
                text: page.shell.trKey("button.browse_menu")
                quiet: true
                alignLeft: true
                enabled: page.backend.active_game >= 0
                Layout.fillWidth: true
                onClicked: browseMenu.popup(0, -browseMenu.height)
                Menu {
                    id: browseMenu
                    MenuItem { text: page.shell.trKey("button.browse"); onTriggered: page.backend.browse("") }
                    MenuItem { text: page.shell.trKey("button.browse_mods"); onTriggered: page.backend.browse("mods") }
                }
            }
            ActionButton {
                text: page.shell.trKey("button.more") + "  ▾"
                quiet: true
                alignLeft: true
                enabled: page.backend.active_game >= 0 && !page.backend.running
                Layout.fillWidth: true
                onClicked: toolsMenu.popup(0, -toolsMenu.height)
                Menu {
                    id: toolsMenu
                    MenuItem { text: page.shell.trKey("tools.build_android"); onTriggered: page.backend.launch(true) }
                    MenuItem { text: page.shell.trKey("tools.generate_mod_list"); onTriggered: page.backend.export_mods(false) }
                    MenuItem { text: page.shell.trKey("tools.generate_launch_scripts"); onTriggered: page.backend.export_mods(true) }
                }
            }
        }
        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.topMargin: 66
            Layout.leftMargin: 20
            Layout.rightMargin: 20
            Layout.bottomMargin: 20
            radius: 8
            color: page.shell.surfaceColor
            border.color: page.shell.outlineColor
            StackLayout {
                anchors.fill: parent
                anchors.margins: 16
                NumberAnimation on opacity {
                    id: sectionFade
                    running: false
                    from: 0
                    to: 1
                    duration: 140
                }
                currentIndex: page.section
                enabled: page.backend.active_game >= 0

                ColumnLayout {
                    spacing: 10
                    Label { text: page.shell.trKey("instance.name") }
                    RowLayout {
                        TextField {
                            id: nameField
                            Layout.fillWidth: true
                            text: page.shell.game.name || ""
                            selectByMouse: true
                            onAccepted: page.backend.rename_game(text)
                        }
                        ActionButton { text: page.shell.trKey("button.save"); onClicked: page.backend.rename_game(nameField.text) }
                    }
                    Label { text: page.shell.trKey("instance.path") }
                    TextField {
                        Layout.fillWidth: true
                        text: page.shell.game.path || ""
                        readOnly: true
                        selectByMouse: true
                    }
                    Label { text: page.shell.trKey("instance.java") }
                    RowLayout {
                        Layout.fillWidth: true
                        TextField {
                            id: javaPathField
                            Layout.fillWidth: true
                            text: page.backend.java_path || ""
                            placeholderText: page.shell.trKey("instance.java_auto")
                            selectByMouse: true
                            onEditingFinished: page.backend.change_java_path(text)
                        }
                        ActionButton { text: page.shell.trKey("button.browse_menu"); onClicked: javaFileDialog.open() }
                    }
                    CheckBox {
                        text: page.shell.trKey("instance.builtin_api")
                        checked: page.backend.builtin_api_enabled
                        onToggled: page.backend.set_builtin_api(checked)
                    }
                    CheckBox {
                        text: page.shell.trKey("instance.disable_steam_api")
                        checked: page.backend.steam_disabled
                        onToggled: page.backend.set_steam_api_disabled(checked)
                    }
                    Label { text: page.shell.trKey("instance.environment") }
                    RowLayout {
                        Layout.fillWidth: true
                        Layout.alignment: Qt.AlignTop
                        TextArea {
                            id: environmentField
                            Layout.fillWidth: true
                            implicitHeight: 76
                            text: page.backend.environment_variables || ""
                            placeholderText: page.shell.trKey("instance.environment_hint")
                            selectByMouse: true
                            wrapMode: TextEdit.WrapAnywhere
                        }
                        ActionButton {
                            text: page.shell.trKey("button.save")
                            onClicked: page.backend.change_environment_variables(environmentField.text)
                        }
                    }
                    CheckBox {
                        text: page.shell.trKey("preferences.debug")
                        checked: page.backend.debug_enabled
                        onToggled: page.backend.set_debug(checked)
                    }
                    Item { Layout.fillHeight: true }
                }
                ColumnLayout {
                    RowLayout {
                        ActionButton { text: page.shell.trKey("playlists.new"); onClicked: nameDialog.begin(false) }
                        ActionButton {
                            text: page.shell.trKey("playlists.edit")
                            enabled: page.backend.active_playlist >= 0 && page.shell.playlistRows.length > 0
                            onClicked: page.shell.openPlaylistEditor()
                        }
                        ActionButton { text: page.shell.trKey("playlists.rename"); onClicked: nameDialog.begin(true) }
                        ActionButton {
                            text: page.shell.trKey("playlists.remove")
                            onClicked: {
                                if (page.shell.playlistRows.length < 2)
                                    page.backend.remove_playlist()
                                else
                                    page.shell.confirmAction(text, page.shell.trKey("dialog.remove_playlist"),
                                                             () => page.backend.remove_playlist())
                            }
                        }
                    }
                    ListView {
                        id: playlists
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        clip: true
                        spacing: 3
                        model: page.shell.playlistRows
                        ScrollBar.vertical: ScrollBar {}
                        delegate: ItemDelegate {
                            id: entry
                            required property int index
                            required property var modelData
                            width: playlists.width
                            highlighted: index === page.backend.active_playlist
                            text: modelData.name
                            contentItem: Label {
                                text: entry.text
                                textFormat: Text.PlainText
                                elide: Text.ElideRight
                                verticalAlignment: Text.AlignVCenter
                            }
                            Component {
                                id: entryFallbackBackground
                                Rectangle {
                                    radius: 4
                                    color: entry.highlighted || entry.down ? entry.palette.mid
                                           : entry.hovered ? entry.palette.alternateBase : "transparent"
                                }
                            }
                            Component.onCompleted: {
                                if (!page.backend.fluent_style)
                                    background = entryFallbackBackground.createObject(entry)
                            }
                            onClicked: page.backend.select_playlist(index)
                            ToolTip.visible: hovered
                            ToolTip.text: page.shell.trKey("playlists.mod_count").replace("%u", modelData.count)
                        }
                    }
                }
                ColumnLayout {
                    RowLayout {
                        Label { text: page.shell.trKey("log.files"); Layout.fillWidth: true }
                        ActionButton { text: page.shell.trKey("button.refresh"); onClicked: page.backend.refresh_history() }
                    }
                    Label { text: page.shell.trKey("log.empty"); visible: page.shell.logs.length === 0 }
                    ListView {
                        id: logs
                        Layout.fillWidth: true
                        Layout.fillHeight: true
                        clip: true
                        model: page.shell.logs
                        ScrollBar.vertical: ScrollBar {}
                        delegate: ItemDelegate {
                            id: entry
                            required property int index
                            required property var modelData
                            width: logs.width
                            text: modelData.name
                            contentItem: Label {
                                text: entry.text
                                textFormat: Text.PlainText
                                elide: Text.ElideRight
                                verticalAlignment: Text.AlignVCenter
                            }
                            highlighted: logs.currentIndex === index
                            Component {
                                id: logFallbackBackground
                                Rectangle {
                                    radius: 4
                                    color: entry.highlighted || entry.down ? entry.palette.mid
                                           : entry.hovered ? entry.palette.alternateBase : "transparent"
                                }
                            }
                            Component.onCompleted: {
                                if (!page.backend.fluent_style)
                                    background = logFallbackBackground.createObject(entry)
                            }
                            onClicked: logs.currentIndex = index
                            onDoubleClicked: page.backend.open_log(modelData.path)
                            Keys.onReturnPressed: page.backend.open_log(modelData.path)
                        }
                    }
                }
            }
        }
    }
    PageHeader {
        shell: page.shell
        title: page.shell.trKey("navigation.manage") + " · " + page.shell.gameName
        anchors.top: parent.top
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.margins: 12
    }
    NativeDialogs.FileDialog {
        id: javaFileDialog
        title: page.shell.trKey("dialog.choose_java")
        onAccepted: page.backend.set_java_file(selectedFile)
    }
    Dialog {
        id: nameDialog
        property bool rename
        anchors.centerIn: parent
        width: Math.min(390, page.width - 32)
        modal: true
        title: page.shell.trKey(rename ? "dialog.rename_playlist" : "dialog.new_playlist")
        function begin(editing) {
            rename = editing
            const rows = page.shell.playlistRows
            const active = page.backend.active_playlist
            name.text = editing && active >= 0 && active < rows.length ? rows[active].name : ""
            open()
            name.forceActiveFocus()
            name.selectAll()
        }
        onAccepted: page.backend.name_playlist(name.text, rename)
        TextField {
            id: name
            placeholderText: page.shell.trKey("playlists.name")
            onAccepted: if (text.trim()) nameDialog.accept()
        }
        footer: DialogButtonBox {
            Button {
                text: page.shell.trKey("button.save")
                enabled: name.text.trim().length > 0
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
            Button { text: page.shell.trKey("button.cancel"); DialogButtonBox.buttonRole: DialogButtonBox.RejectRole }
        }
    }
}
