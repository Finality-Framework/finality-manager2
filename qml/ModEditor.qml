import QtQuick
import QtQuick.Controls
import QtQuick.Controls.impl
import QtQuick.Dialogs as NativeDialogs
import QtQuick.Layouts

Item {
    id: editor
    required property var shell
    readonly property var backend: shell.backend
    property string playlistName: ""
    property int selectedCount: 0
    property var visibleRows: []
    ListModel { id: allMods }

    function reload() {
        const backend = editor.backend
        if (backend.active_playlist < 0)
            return
        const rows = editor.shell.playlistRows
        const active = backend.active_playlist
        editor.playlistName = active >= 0 && active < rows.length ? rows[active].name : ""
        allMods.clear()
        let parsed = []
        try {
            parsed = JSON.parse(backend.mods_json() || "[]")
        } catch (error) {
            parsed = []
        }
        for (const mod of parsed) {
            allMods.append({
                "name": mod.name || "",
                "identifier": mod.identifier || "",
                "duplicate": !!mod.duplicate,
                "source": mod.source || "",
                "description": mod.description || "",
                "workshop": !!mod.workshop,
                "selected": !!mod.selected,
                "path": mod.path || "",
                "version": mod.version || "",
                "author": mod.author || "",
                "icon": mod.icon || ""
            })
        }
        editor.refreshFilter()
    }

    function refreshFilter() {
        const rows = []
        const query = search.text.trim().toLowerCase()
        let checked = 0
        for (let row = 0; row < allMods.count; ++row) {
            const entry = allMods.get(row)
            if (entry.selected)
                ++checked
            if (query.length > 0) {
                const haystack = (entry.name + "\n" + entry.author + "\n" + entry.identifier).toLowerCase()
                if (!haystack.includes(query))
                    continue
            }
            if (sourceFilter.currentIndex === 1 && entry.workshop)
                continue
            if (sourceFilter.currentIndex === 2 && !entry.workshop)
                continue
            if (stateFilter.currentIndex === 1 && !entry.selected)
                continue
            if (stateFilter.currentIndex === 2 && entry.selected)
                continue
            rows.push(row)
        }
        editor.selectedCount = checked
        editor.visibleRows = rows
    }

    function setVisibleMods(selected) {
        for (const row of editor.visibleRows)
            allMods.setProperty(row, "selected", selected)
        editor.refreshFilter()
    }

    function setModSelected(row, selected) {
        if (row < 0 || row >= allMods.count)
            return
        allMods.setProperty(row, "selected", selected)
        editor.refreshFilter()
    }

    function subtitle(entry) {
        const parts = []
        if (entry.author && entry.author.length > 0)
            parts.push(entry.author)
        else if (entry.source)
            parts.push(entry.source)
        if (entry.identifier)
            parts.push(entry.identifier)
        return parts.join(" | ")
    }

    function openInfo(entry) {
        infoDialog.entry = entry
        infoDialog.open()
    }

    function save() {
        const known = []
        const selected = []
        for (let row = 0; row < allMods.count; ++row) {
            const entry = allMods.get(row)
            known.push(entry.identifier)
            if (entry.selected)
                selected.push(entry.identifier)
        }
        editor.backend.save_mods(JSON.stringify(known), JSON.stringify(selected))
        editor.shell.goHome()
    }

    Component.onCompleted: reload()

    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 12
        spacing: 12
        PageHeader {
            shell: editor.shell
            title: editor.shell.trKey("playlists.edit") + " · " + editor.playlistName
            Layout.fillWidth: true
        }
        Rectangle {
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.margins: 8
            radius: 8
            color: editor.shell.surfaceColor
            border.color: editor.shell.outlineColor
            ColumnLayout {
                anchors.fill: parent
                anchors.margins: 14
                spacing: 10
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 8
                    ActionButton {
                        text: editor.shell.trKey("button.refresh")
                        iconSource: "qrc:/icons/FluentArrowClockwise24Filled.png"
                        onClicked: editor.reload()
                    }
                    ActionButton {
                        text: editor.shell.trKey("mods.add")
                        iconSource: "qrc:/icons/FluentAdd24Filled.png"
                        enabled: editor.backend.active_game >= 0
                        onClicked: modFolder.open()
                    }
                    ActionButton {
                        text: editor.shell.trKey("mods.open_folder")
                        iconSource: "qrc:/icons/FluentFolder24Filled.png"
                        enabled: editor.backend.active_game >= 0
                        onClicked: editor.backend.browse("mods")
                    }
                    Item { Layout.fillWidth: true }
                    ComboBox {
                        id: sourceFilter
                        model: [editor.shell.trKey("mods.source_all"), editor.shell.trKey("mods.local"), editor.shell.trKey("mods.steam")]
                        onActivated: editor.refreshFilter()
                    }
                    ComboBox {
                        id: stateFilter
                        model: [editor.shell.trKey("mods.state_all"), editor.shell.trKey("mods.state_enabled"), editor.shell.trKey("mods.state_disabled")]
                        onActivated: editor.refreshFilter()
                    }
                    RowLayout {
                        spacing: 6
                        ColorImage {
                            source: "qrc:/icons/FluentSearch24Filled.png"
                            color: editor.shell.foregroundColor
                            sourceSize: Qt.size(18, 18)
                            Layout.preferredWidth: 18
                            Layout.preferredHeight: 18
                            opacity: 0.7
                        }
                        TextField {
                            id: search
                            Layout.preferredWidth: 190
                            placeholderText: editor.shell.trKey("mods.search")
                            selectByMouse: true
                            onTextEdited: editor.refreshFilter()
                        }
                    }
                }
                ListView {
                    id: list
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    clip: true
                    spacing: 0
                    model: editor.visibleRows
                    ScrollBar.vertical: ScrollBar {}
                    delegate: ItemDelegate {
                        id: modRow
                        required property int modelData
                        readonly property var entry: allMods.get(modelData)
                        readonly property bool hasIcon: entry.icon !== undefined && entry.icon.length > 0
                        width: list.width
                        height: 68
                        leftPadding: 12
                        rightPadding: 8
                        topPadding: 8
                        bottomPadding: 8
                        background: Rectangle {
                            color: modRow.down || modRow.hovered ? modRow.palette.alternateBase : "transparent"
                            Rectangle {
                                anchors.bottom: parent.bottom
                                width: parent.width
                                height: 1
                                color: editor.shell.outlineColor
                                opacity: 0.5
                            }
                        }
                        contentItem: RowLayout {
                            spacing: 12
                            Rectangle {
                                Layout.preferredWidth: 44
                                Layout.preferredHeight: 44
                                Layout.alignment: Qt.AlignVCenter
                                radius: 6
                                color: modRow.palette.alternateBase
                                clip: true
                                Image {
                                    visible: modRow.hasIcon
                                    anchors.fill: parent
                                    anchors.margins: 2
                                    source: modRow.hasIcon ? modRow.entry.icon : ""
                                    fillMode: Image.PreserveAspectFit
                                    asynchronous: true
                                }
                                ColorImage {
                                    visible: !modRow.hasIcon
                                    anchors.fill: parent
                                    anchors.margins: 10
                                    source: "qrc:/icons/FluentAppsList24Filled.png"
                                    color: modRow.palette.buttonText
                                    fillMode: Image.PreserveAspectFit
                                    opacity: modRow.hasIcon ? 0 : 0.55
                                }
                            }
                            ColumnLayout {
                                Layout.fillWidth: true
                                Layout.fillHeight: true
                                spacing: 2
                                RowLayout {
                                    Layout.fillWidth: true
                                    spacing: 8
                                    Label {
                                        text: modRow.entry.name
                                        textFormat: Text.PlainText
                                        font.pixelSize: 15
                                        font.weight: Font.DemiBold
                                        elide: Text.ElideRight
                                        Layout.maximumWidth: Math.max(80, list.width * 0.62)
                                    }
                                    Rectangle {
                                        visible: modRow.entry.version !== undefined && modRow.entry.version.length > 0
                                        radius: height / 2
                                        color: modRow.palette.highlight
                                        implicitHeight: 22
                                        implicitWidth: versionLabel.implicitWidth + 16
                                        Label {
                                            id: versionLabel
                                            anchors.centerIn: parent
                                            text: modRow.entry.version || ""
                                            textFormat: Text.PlainText
                                            color: modRow.palette.highlightedText
                                            font.pixelSize: 11
                                            font.weight: Font.DemiBold
                                        }
                                    }
                                    Item { Layout.fillWidth: true }
                                }
                                Label {
                                    text: editor.subtitle(modRow.entry)
                                    textFormat: Text.PlainText
                                    font.pixelSize: 12
                                    opacity: 0.65
                                    elide: Text.ElideRight
                                    Layout.fillWidth: true
                                }
                            }
                            IconButton {
                                iconSource: "qrc:/icons/FluentFolder24Filled.png"
                                hint: editor.shell.trKey("mods.open_folder")
                                Layout.preferredWidth: 36
                                Layout.preferredHeight: 36
                                onClicked: editor.backend.open_path(modRow.entry.path || "")
                            }
                            IconButton {
                                iconSource: "qrc:/icons/FluentInfo24Filled.png"
                                hint: editor.shell.trKey("mods.info")
                                Layout.preferredWidth: 36
                                Layout.preferredHeight: 36
                                onClicked: editor.openInfo(modRow.entry)
                            }
                            ModSwitch {
                                Layout.alignment: Qt.AlignVCenter
                                checked: modRow.entry.selected
                                onToggled: editor.setModSelected(modRow.modelData, checked)
                            }
                        }
                    }
                }
                Label {
                    visible: allMods.count === 0
                    text: editor.shell.trKey("playlists.no_mods")
                    horizontalAlignment: Text.AlignHCenter
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    verticalAlignment: Text.AlignVCenter
                    opacity: 0.7
                }
                RowLayout {
                    Layout.fillWidth: true
                    spacing: 8
                    ActionButton { text: editor.shell.trKey("playlists.select_all"); onClicked: editor.setVisibleMods(true) }
                    ActionButton { text: editor.shell.trKey("playlists.select_none"); onClicked: editor.setVisibleMods(false) }
                    Item { Layout.fillWidth: true }
                    Label { text: editor.shell.trKey("playlists.selected").replace("%u", editor.selectedCount) }
                    ActionButton {
                        text: editor.shell.trKey("button.save")
                        primary: true
                        onClicked: editor.save()
                    }
                    ActionButton {
                        text: editor.shell.trKey("button.cancel")
                        onClicked: editor.shell.goHome()
                    }
                }
            }
        }
    }

    NativeDialogs.FolderDialog {
        id: modFolder
        title: editor.shell.trKey("dialog.choose_mod")
        onAccepted: {
            editor.backend.add_mod(selectedFolder)
            editor.reload()
        }
    }

    Dialog {
        id: infoDialog
        property var entry: ({})
        anchors.centerIn: parent
        width: Math.min(520, editor.width - 48)
        modal: true
        title: editor.shell.trKey("mods.info")
        contentItem: ColumnLayout {
            spacing: 12
            RowLayout {
                Layout.fillWidth: true
                spacing: 14
                Rectangle {
                    Layout.preferredWidth: 56
                    Layout.preferredHeight: 56
                    radius: 8
                    color: infoDialog.palette.alternateBase
                    clip: true
                    Image {
                        visible: (infoDialog.entry.icon || "").length > 0
                        anchors.fill: parent
                        anchors.margins: 3
                        source: (infoDialog.entry.icon || "").length > 0 ? infoDialog.entry.icon : ""
                        fillMode: Image.PreserveAspectFit
                        asynchronous: true
                    }
                    ColorImage {
                        visible: (infoDialog.entry.icon || "").length === 0
                        anchors.fill: parent
                        anchors.margins: 12
                        source: "qrc:/icons/FluentAppsList24Filled.png"
                        color: infoDialog.palette.buttonText
                        fillMode: Image.PreserveAspectFit
                        opacity: 0.55
                    }
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: 5
                    Label {
                        text: infoDialog.entry.name || ""
                        textFormat: Text.PlainText
                        font.pixelSize: 19
                        font.weight: Font.DemiBold
                        wrapMode: Text.Wrap
                        Layout.fillWidth: true
                    }
                    Rectangle {
                        visible: (infoDialog.entry.version || "").length > 0
                        radius: height / 2
                        color: infoDialog.palette.highlight
                        implicitHeight: 22
                        implicitWidth: infoVersion.implicitWidth + 16
                        Label {
                            id: infoVersion
                            anchors.centerIn: parent
                            text: infoDialog.entry.version || ""
                            textFormat: Text.PlainText
                            color: infoDialog.palette.highlightedText
                            font.pixelSize: 11
                            font.weight: Font.DemiBold
                        }
                    }
                }
            }
            GridLayout {
                Layout.fillWidth: true
                columns: 2
                columnSpacing: 14
                rowSpacing: 7
                Label {
                    visible: (infoDialog.entry.author || "").length > 0
                    text: editor.shell.trKey("mods.info.author")
                    opacity: 0.65
                }
                Text {
                    visible: (infoDialog.entry.author || "").length > 0
                    Layout.fillWidth: true
                    text: infoDialog.entry.author || ""
                    textFormat: Text.PlainText
                    color: editor.shell.foregroundColor
                    wrapMode: Text.Wrap
                }
                Label { text: editor.shell.trKey("mods.info.source"); opacity: 0.65 }
                Text {
                    Layout.fillWidth: true
                    text: infoDialog.entry.source || ""
                    textFormat: Text.PlainText
                    color: editor.shell.foregroundColor
                    wrapMode: Text.Wrap
                }
                Label { text: editor.shell.trKey("mods.info.id"); opacity: 0.65 }
                Text {
                    Layout.fillWidth: true
                    text: infoDialog.entry.identifier || ""
                    textFormat: Text.PlainText
                    color: editor.shell.foregroundColor
                    wrapMode: Text.WrapAnywhere
                }
                Label { text: editor.shell.trKey("mods.info.path"); opacity: 0.65 }
                Text {
                    Layout.fillWidth: true
                    text: infoDialog.entry.path || ""
                    textFormat: Text.PlainText
                    color: editor.shell.foregroundColor
                    wrapMode: Text.WrapAnywhere
                }
            }
            Label {
                text: editor.shell.trKey("mods.info.description")
                opacity: 0.65
                Layout.topMargin: 2
            }
            ScrollView {
                id: descScroll
                Layout.fillWidth: true
                Layout.preferredHeight: Math.min(descriptionText.implicitHeight, 150)
                clip: true
                contentWidth: availableWidth
                ScrollBar.vertical: ScrollBar {}
                Text {
                    id: descriptionText
                    width: descScroll.availableWidth
                    text: (infoDialog.entry.description || "").length > 0
                          ? infoDialog.entry.description
                          : editor.shell.trKey("mods.no_desc")
                    textFormat: Text.PlainText
                    color: editor.shell.foregroundColor
                    wrapMode: Text.Wrap
                }
            }
        }
        footer: DialogButtonBox {
            Button {
                text: editor.shell.trKey("button.ok")
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
    }
}
