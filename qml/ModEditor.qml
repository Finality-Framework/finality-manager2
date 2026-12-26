import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Dialog {
    id: editor
    required property var shell
    modal: true
    anchors.centerIn: parent
    width: Math.min(820, shell.width - 50)
    height: Math.min(570, shell.height - 74)
    property string playlistName
    property int selectedCount: 0
    property var visibleRows: []
    ListModel { id: allMods }

    function begin() {
        const backend = shell.backend
        if (backend.active_playlist < 0)
            return
        const rows = shell.playlistRows
        playlistName = backend.active_playlist < rows.length ? rows[backend.active_playlist].name : ""
        search.text = ""
        sourceFilter.currentIndex = 0
        stateFilter.currentIndex = 0
        allMods.clear()
        let parsed = []
        try { parsed = JSON.parse(backend.mods_json() || "[]") } catch (error) { parsed = [] }
        for (const mod of parsed)
            allMods.append(mod)
        refreshFilter()
        open()
    }

    function refreshFilter() {
        const rows = []
        const query = search.text.toLowerCase()
        let checked = 0
        for (let row = 0; row < allMods.count; ++row) {
            const entry = allMods.get(row)
            if (entry.selected)
                ++checked
            if (!entry.name.toLowerCase().includes(query))
                continue
            if (sourceFilter.currentIndex && (sourceFilter.currentIndex === 2) !== entry.workshop)
                continue
            if (stateFilter.currentIndex && (stateFilter.currentIndex === 1) !== entry.selected)
                continue
            rows.push(row)
        }
        selectedCount = checked
        if (rows.length !== visibleRows.length || rows.some((row, index) => row !== visibleRows[index]))
            visibleRows = rows
    }

    function setVisibleMods(selected) {
        for (const row of visibleRows)
            allMods.setProperty(row, "selected", selected)
        refreshFilter()
    }

    title: shell.trKey("playlists.edit") + " · " + playlistName
    onAccepted: {
        const known = []
        const selected = []
        for (let row = 0; row < allMods.count; ++row) {
            const entry = allMods.get(row)
            known.push(entry.identifier)
            if (entry.selected)
                selected.push(entry.identifier)
        }
        shell.backend.save_mods(JSON.stringify(known), JSON.stringify(selected))
    }
    contentItem: ColumnLayout {
        RowLayout {
            TextField {
                id: search
                Layout.fillWidth: true
                placeholderText: editor.shell.trKey("mods.search")
                onTextEdited: editor.refreshFilter()
            }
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
        }
        ListView {
            id: list
            Layout.fillWidth: true
            Layout.fillHeight: true
            model: editor.visibleRows
            clip: true
            ScrollBar.vertical: ScrollBar {}
            delegate: RowLayout {
                id: modRow
                required property int modelData
                readonly property var entry: allMods.get(modelData)
                width: list.width - 12
                spacing: 8
                CheckBox {
                    Layout.fillWidth: true
                    text: modRow.entry.name
                    checked: modRow.entry.selected
                    ToolTip.visible: hovered && modRow.entry.description !== ""
                    ToolTip.text: modRow.entry.description
                    onToggled: {
                        allMods.setProperty(modRow.modelData, "selected", checked)
                        editor.refreshFilter()
                    }
                }
                Label { text: modRow.entry.source; textFormat: Text.PlainText }
                Label {
                    visible: modRow.entry.duplicate
                    text: modRow.entry.identifier
                    textFormat: Text.PlainText
                    Layout.maximumWidth: list.width / 3
                    elide: Text.ElideMiddle
                    horizontalAlignment: Text.AlignRight
                    ToolTip.visible: identifierHover.hovered
                    ToolTip.text: text
                    HoverHandler { id: identifierHover }
                }
            }
        }
        RowLayout {
            ActionButton { text: editor.shell.trKey("playlists.select_all"); onClicked: editor.setVisibleMods(true) }
            ActionButton { text: editor.shell.trKey("playlists.select_none"); onClicked: editor.setVisibleMods(false) }
            Item { Layout.fillWidth: true }
            Label { text: editor.shell.trKey("playlists.selected").replace("%u", editor.selectedCount) }
        }
    }
    footer: DialogButtonBox {
        Button { text: editor.shell.trKey("button.save"); DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole }
        Button { text: editor.shell.trKey("button.cancel"); DialogButtonBox.buttonRole: DialogButtonBox.RejectRole }
    }
}
