import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Item {
    id: page
    required property var shell
    readonly property var backend: shell.backend

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 12
        spacing: 16
        PageHeader { shell: page.shell; title: page.shell.trKey("navigation.instances"); Layout.fillWidth: true }
        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.margins: 8
            radius: 8
            color: page.shell.surfaceColor
            border.color: page.shell.outlineColor
            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 16
                RowLayout {
                    ActionButton { text: page.shell.trKey("button.add"); onClicked: page.shell.addGame() }
                    ActionButton { text: page.shell.trKey("button.detect_steam"); onClicked: page.backend.scan_steam(true) }
                    ActionButton {
                        text: page.shell.trKey("button.remove")
                        iconSource: "qrc:/icons/FluentDelete24Filled.png"
                        destructive: true
                        enabled: page.backend.active_game >= 0
                        onClicked: page.shell.confirmAction(text, page.shell.game.path, () => page.backend.remove_game())
                    }
                }
                Label {
                    visible: page.shell.games.length === 0
                    text: page.shell.trKey("empty.instances")
                    wrapMode: Text.Wrap
                    Layout.fillWidth: true
                }
                ListView {
                    id: instances
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    model: page.shell.games
                    clip: true
                    spacing: 3
                    ScrollBar.vertical: ScrollBar {}
                    delegate: ItemDelegate {
                        id: gameRow
                        required property int index
                        required property var modelData
                        width: instances.width
                        height: 58
                        highlighted: page.backend.active_game === index
                        Accessible.name: modelData.name
                        Component {
                            id: gameFallbackBackground
                            Rectangle {
                                radius: 4
                                color: gameRow.highlighted || gameRow.down ? gameRow.palette.mid
                                       : gameRow.hovered ? gameRow.palette.alternateBase : "transparent"
                            }
                        }
                        Component.onCompleted: {
                            if (!page.backend.fluent_style)
                                background = gameFallbackBackground.createObject(gameRow)
                        }
                        onClicked: page.backend.select_game(index)
                        contentItem: RowLayout {
                            spacing: 12
                            RadioButton {
                                checked: gameRow.highlighted
                                focusPolicy: Qt.NoFocus
                                Accessible.ignored: true
                                onClicked: page.backend.select_game(gameRow.index)
                            }
                            Image {
                                source: gameRow.modelData.icon
                                fillMode: Image.PreserveAspectFit
                                Layout.preferredWidth: 30
                                Layout.preferredHeight: 30
                            }
                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: 2
                                Label {
                                    text: gameRow.modelData.name
                                    textFormat: Text.PlainText
                                    Layout.fillWidth: true
                                    elide: Text.ElideRight
                                }
                                Label {
                                    text: gameRow.modelData.path
                                    textFormat: Text.PlainText
                                    Layout.fillWidth: true
                                    elide: Text.ElideMiddle
                                    opacity: 0.75
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
