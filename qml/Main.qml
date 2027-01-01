import QtQuick
import QtQuick.Controls
import QtQuick.Dialogs as NativeDialogs
import QtQuick.Layouts
import QtQuick.Window
import io.github.finalityframework.FinalityManager

ApplicationWindow {
    id: window
    readonly property var backend: Manager
    readonly property alias backdrop: workspace

    function parseList(text) {
        try {
            const value = JSON.parse(text || "[]")
            return Array.isArray(value) ? value : []
        } catch (error) {
            return []
        }
    }
    function parseObject(text) {
        try {
            const value = JSON.parse(text || "{}")
            return value && typeof value === "object" ? value : ({})
        } catch (error) {
            return ({})
        }
    }

    readonly property var games: parseList(backend.games_json)
    readonly property var game: parseObject(backend.game_json)
    readonly property var playlistRows: parseList(backend.playlist_rows_json)
    readonly property var logs: parseList(backend.logs_json)
    readonly property url wallpaperSource: backend.background_url
    readonly property bool fluentStyle: backend.fluent_style
    readonly property bool isDark: backend.theme === 2 || (backend.theme === 0 && Application.styleHints.colorScheme === Qt.Dark)
    readonly property string gameName: backend.active_game >= 0 && game.name ? game.name : trKey("instance.none")
    readonly property bool canGoBack: screens.depth > 1 && !screens.busy
    readonly property string currentTitle: canGoBack && screens.currentItem && screens.currentItem.pageTitle !== undefined
                                           ? screens.currentItem.pageTitle : trKey("app.title")
    readonly property color foregroundColor: fluentStyle
                                             ? (isDark ? "#ffffff" : "#1a1a1a")
                                             : (isDark ? "#f1f4fa" : "#172130")
    readonly property color baseColor: fluentStyle
                                      ? (isDark ? "#2d2d2d" : "#ffffff")
                                      : (isDark ? "#202630" : "#ffffff")
    readonly property color surfaceColor: fluentStyle
                                         ? (isDark ? "#e62b2b2b" : "#f2ffffff")
                                         : (isDark ? "#e9222630" : "#edf9faff")
    readonly property color outlineColor: fluentStyle
                                         ? (isDark ? "#33ffffff" : "#1a000000")
                                         : (isDark ? "#65414b5c" : "#658898aa")

    width: 1090
    height: 730
    minimumWidth: 720
    minimumHeight: 470
    visible: true
    flags: Qt.Window | Qt.FramelessWindowHint
    title: currentTitle
    color: fluentStyle
           ? (isDark ? "#202020" : "#f3f3f3")
           : (isDark ? "#181b22" : "#f1f4fa")

    palette.window: fluentStyle
                    ? (isDark ? "#202020" : "#f3f3f3")
                    : (isDark ? "#181b22" : "#f1f4fa")
    palette.windowText: foregroundColor
    palette.text: foregroundColor
    palette.buttonText: foregroundColor
    palette.button: fluentStyle
                    ? (isDark ? "#2d2d2d" : "#fdfdfd")
                    : (isDark ? "#303744" : "#ffffff")
    palette.base: baseColor
    palette.alternateBase: fluentStyle
                           ? (isDark ? "#333333" : "#f5f5f5")
                           : (isDark ? "#3c4758" : "#e3ebf6")
    palette.light: fluentStyle
                   ? (isDark ? "#4a4a4a" : "#ffffff")
                   : (isDark ? "#4a5668" : "#ffffff")
    palette.midlight: fluentStyle
                      ? (isDark ? "#3a3a3a" : "#e5e5e5")
                      : (isDark ? "#3c4758" : "#d6e1ee")
    palette.mid: fluentStyle
                 ? (isDark ? "#4a4a4a" : "#d1d1d1")
                 : (isDark ? "#4a5668" : "#adbacb")
    palette.dark: fluentStyle
                  ? (isDark ? "#6a6a6a" : "#8a8a8a")
                  : (isDark ? "#5f6c80" : "#7d8fa6")
    palette.highlight: fluentStyle
                       ? (isDark ? "#60cdff" : "#005fb8")
                       : (isDark ? "#78baff" : "#145ea8")
    palette.accent: fluentStyle
                    ? (isDark ? "#60cdff" : "#005fb8")
                    : (isDark ? "#78baff" : "#145ea8")
    palette.highlightedText: fluentStyle
                             ? (isDark ? "#000000" : "#ffffff")
                             : (isDark ? "#122130" : "#ffffff")
    palette.placeholderText: fluentStyle
                             ? (isDark ? "#b0b0b0" : "#6b6b6b")
                             : (isDark ? "#aeb9ca" : "#506178")
    palette.toolTipBase: baseColor
    palette.toolTipText: foregroundColor
    palette.shadow: "#000000"

    function trKey(key) {
        return backend.text(key, backend.language)
    }

    function goHome() {
        if (screens.depth > 1 && !screens.busy)
            screens.pop()
    }

    function showScreen(page) {
        if (screens.depth === 1 && !screens.busy)
            screens.push(page)
    }

    function openPlaylistEditor() {
        if (screens.depth >= 1 && !screens.busy)
            screens.push(modEditorPage)
    }

    function notify(message, title) {
        notice.title = title || window.title
        notice.message = message
        notice.open()
    }

    function confirmAction(title, message, callback) {
        confirmation.title = title
        confirmation.message = message
        confirmation.callback = callback
        confirmation.open()
    }

    function toggleMaximized() {
        if (visibility === Window.Maximized)
            showNormal()
        else
            showMaximized()
    }

    Component.onCompleted: backend.check_updates()

    onClosing: close => {
        if (backend.running) {
            close.accepted = false
            confirmAction(trKey("button.close"), trKey("dialog.terminate"), () => {
                quitWhenStopped = true
                backend.stop_process()
            })
        }
    }
    property bool quitWhenStopped: false

    Shortcut {
        sequence: "Alt+Left"
        enabled: screens.depth > 1
        onActivated: window.goHome()
    }

    Connections {
        target: window.backend
        function onNotice(message) {
            if (liveLog.visible)
                liveLog.showNotice(message)
            else
                window.notify(message)
        }
        function onProduct_requested(path) {
            productDialog.path = path
            productChoice.currentIndex = 0
            productDialog.open()
        }
        function onLog_opened(name) { liveLog.openLog(name, window.backend.auto_open_log) }
        function onLog_output(text) { liveLog.appendOutput(text) }
        function onUpdate_available(version, url) {
            updateDialog.latestVersion = version
            updateDialog.url = url
            updateDialog.open()
        }
        function onRunningChanged() {
            if (!window.backend.running && window.quitWhenStopped)
                Qt.callLater(window.close)
        }
    }

    header: Rectangle {
        height: 40
        color: window.fluentStyle
               ? (window.isDark ? "#202020" : "#f3f3f3")
               : (window.isDark ? "#1c222e" : "#e8eff8")
        RowLayout {
            anchors.fill: parent
            spacing: 0
            Item {
                Layout.preferredWidth: 38
                Layout.preferredHeight: 38
                Layout.leftMargin: 4
                Image {
                    anchors.centerIn: parent
                    visible: !window.canGoBack
                    source: "qrc:/logo.png"
                    fillMode: Image.PreserveAspectFit
                    width: 22
                    height: 22
                    opacity: 0.85
                }
                Label {
                    anchors.centerIn: parent
                    visible: window.canGoBack
                    text: "←"
                    textFormat: Text.PlainText
                    color: window.foregroundColor
                    font.pixelSize: 20
                }
                MouseArea {
                    id: backButton
                    anchors.fill: parent
                    enabled: window.canGoBack
                    hoverEnabled: true
                    cursorShape: window.canGoBack ? Qt.PointingHandCursor : Qt.ArrowCursor
                    onClicked: window.goHome()
                    ToolTip.visible: containsMouse && window.canGoBack
                    ToolTip.text: window.trKey("navigation.back")
                }
            }
            Item {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Label {
                    anchors.fill: parent
                    anchors.leftMargin: 4
                    anchors.rightMargin: 8
                    text: window.title
                    textFormat: Text.PlainText
                    verticalAlignment: Text.AlignVCenter
                    elide: Text.ElideRight
                    font.weight: Font.DemiBold
                }
                TapHandler { onDoubleTapped: window.toggleMaximized() }
                DragHandler {
                    target: null
                    onActiveChanged: if (active) window.startSystemMove()
                }
            }
            ActionButton {
                text: "−"
                hint: window.trKey("window.minimize")
                quiet: true
                Layout.preferredWidth: 46
                Layout.preferredHeight: window.fluentStyle ? 36 : 38
                onClicked: window.showMinimized()
            }
            ActionButton {
                text: window.visibility === Window.Maximized ? "❐" : "□"
                hint: window.trKey("window.maximize")
                quiet: true
                Layout.preferredWidth: 46
                Layout.preferredHeight: window.fluentStyle ? 36 : 38
                onClicked: window.toggleMaximized()
            }
            ActionButton {
                text: "×"
                hint: window.trKey("window.close")
                quiet: true
                Layout.preferredWidth: 46
                Layout.preferredHeight: window.fluentStyle ? 36 : 38
                onClicked: window.close()
            }
        }
        MouseArea {
            anchors.top: parent.top
            anchors.left: parent.left
            anchors.right: parent.right
            height: 5
            enabled: window.visibility === Window.Windowed
            cursorShape: Qt.SizeVerCursor
            onPressed: window.startSystemResize(Qt.TopEdge)
        }
    }

    Item {
        id: workspace
        anchors.fill: parent
        clip: true
        Image {
            anchors.fill: parent
            source: window.wallpaperSource
            asynchronous: true
            fillMode: Image.PreserveAspectCrop
        }
        Rectangle {
            anchors.fill: parent
            color: window.fluentStyle
                   ? (window.isDark ? "#a61c1c1c" : "#a6f3f3f3")
                   : (window.isDark ? "#9b141924" : "#8be7eef8")
        }
        StackView {
            id: screens
            anchors.fill: parent
            initialItem: home
            pushEnter: Transition {
                NumberAnimation { property: "opacity"; from: 0; to: 1; duration: window.backend.animations ? 160 : 0 }
            }
            pushExit: Transition {}
            popEnter: Transition {
                NumberAnimation { property: "opacity"; from: 0; to: 1; duration: window.backend.animations ? 160 : 0 }
            }
            popExit: Transition {}
        }
        Repeater {
            model: [Qt.LeftEdge, Qt.RightEdge, Qt.BottomEdge,
                    Qt.LeftEdge | Qt.BottomEdge, Qt.RightEdge | Qt.BottomEdge]
            MouseArea {
                required property int modelData
                readonly property bool leftEdge: Boolean(modelData & Qt.LeftEdge)
                readonly property bool rightEdge: Boolean(modelData & Qt.RightEdge)
                readonly property bool bottomEdge: Boolean(modelData & Qt.BottomEdge)
                width: leftEdge || rightEdge ? (bottomEdge ? 12 : 5) : workspace.width
                height: bottomEdge ? (leftEdge || rightEdge ? 12 : 5) : workspace.height
                x: rightEdge ? workspace.width - width : 0
                y: bottomEdge ? workspace.height - height : 0
                enabled: window.visibility === Window.Windowed
                cursorShape: bottomEdge ? (leftEdge ? Qt.SizeBDiagCursor : rightEdge ? Qt.SizeFDiagCursor : Qt.SizeVerCursor)
                                        : Qt.SizeHorCursor
                onPressed: window.startSystemResize(modelData)
            }
        }
    }

    Component {
        id: home
        Item {
            RowLayout {
                anchors.fill: parent
                spacing: 0
                Sidebar {
                    Layout.fillHeight: true
                    Layout.preferredWidth: 220
                    backdrop: workspace
                    dark: window.isDark
                    fluent: window.fluentStyle
                    wallpaper: window.wallpaperSource
                    ActionButton {
                        text: window.trKey("navigation.manage")
                        iconSource: window.game.icon || ""
                        tintIcon: false
                        quiet: true
                        alignLeft: true
                        Layout.fillWidth: true
                        onClicked: window.showScreen(managePage)
                    }
                    ActionButton {
                        text: window.trKey("navigation.instances")
                        iconSource: "qrc:/icons/FluentAppsList24Filled.png"
                        quiet: true
                        alignLeft: true
                        Layout.fillWidth: true
                        onClicked: window.showScreen(instancePage)
                    }
                    Item { Layout.fillHeight: true }
                    ActionButton {
                        text: window.trKey("navigation.settings")
                        iconSource: "qrc:/icons/FluentSettings24Filled.png"
                        quiet: true
                        alignLeft: true
                        Layout.fillWidth: true
                        onClicked: window.showScreen(settingsPage)
                    }
                    ActionButton {
                        text: window.trKey("about.title")
                        iconSource: "qrc:/icons/FluentInfo24Filled.png"
                        quiet: true
                        alignLeft: true
                        Layout.fillWidth: true
                        onClicked: aboutDialog.open()
                    }
                }
                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Layout.margins: 30
                    spacing: 8
                    RowLayout {
                        Layout.fillWidth: true
                        spacing: 12
                        Image {
                            source: window.game.icon || ""
                            visible: window.backend.active_game >= 0
                            fillMode: Image.PreserveAspectFit
                            Layout.preferredWidth: 44
                            Layout.preferredHeight: 44
                        }
                        Label {
                            text: window.gameName
                            textFormat: Text.PlainText
                            Layout.fillWidth: true
                            font.pixelSize: 34
                            font.weight: Font.DemiBold
                            elide: Text.ElideRight
                        }
                    }
                    Label {
                        text: window.game.path || window.trKey("status.choose")
                        textFormat: Text.PlainText
                        Layout.fillWidth: true
                        elide: Text.ElideMiddle
                    }
                    Label {
                        visible: window.backend.active_playlist >= 0 && window.playlistRows.length > 0
                        text: visible ? window.trKey("details.active_playlist").replace("%s", window.playlistRows[window.backend.active_playlist].name) : ""
                        textFormat: Text.PlainText
                        Layout.fillWidth: true
                        elide: Text.ElideRight
                    }
                    Label {
                        visible: window.backend.active_playlist >= 0
                        text: window.trKey("details.enabled_mods").replace("%u", window.backend.enabled_mods)
                    }
                    Item { Layout.fillHeight: true }
                    RowLayout {
                        Layout.fillWidth: true
                        Label {
                            Layout.fillWidth: true
                            text: window.trKey("details.loader_version").replace("%s", window.backend.loader_version)
                            elide: Text.ElideRight
                        }
                        RowLayout {
                            spacing: 2
                            ActionButton {
                                objectName: "launchGame"
                                primary: true
                                text: window.trKey("button.launch")
                                Layout.preferredWidth: Math.max(174, implicitWidth)
                                Layout.preferredHeight: window.fluentStyle ? 44 : 50
                                enabled: window.backend.active_playlist >= 0 && !window.backend.running
                                onClicked: window.backend.launch(false)
                            }
                            ActionButton {
                                objectName: "quickInstance"
                                primary: true
                                text: "▾"
                                hint: window.trKey("instance.quick_switch")
                                Layout.preferredWidth: window.fluentStyle ? 44 : 42
                                Layout.preferredHeight: window.fluentStyle ? 44 : 50
                                enabled: window.games.length > 0
                                onClicked: quickMenu.popup(width - quickMenu.width, -quickMenu.height)
                                Menu {
                                    id: quickMenu
                                    width: 272
                                    Instantiator {
                                        model: window.games
                                        delegate: MenuItem {
                                            id: gameOption
                                            required property var modelData
                                            required property int index
                                            text: modelData.name
                                            contentItem: RowLayout {
                                                spacing: 8
                                                Item { Layout.preferredWidth: 20 }
                                                Image {
                                                    source: gameOption.modelData.icon
                                                    fillMode: Image.PreserveAspectFit
                                                    Layout.preferredWidth: 24
                                                    Layout.preferredHeight: 24
                                                }
                                                Label {
                                                    text: gameOption.text
                                                    textFormat: Text.PlainText
                                                    elide: Text.ElideRight
                                                    Layout.fillWidth: true
                                                }
                                            }
                                            checkable: true
                                            checked: index === window.backend.active_game
                                            onTriggered: window.backend.select_game(index)
                                        }
                                        onObjectAdded: (index, item) => quickMenu.insertItem(index, item)
                                        onObjectRemoved: (index, item) => quickMenu.removeItem(index)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    Component { id: managePage; ManagePage { shell: window } }
    Component { id: modEditorPage; ModEditor { shell: window } }
    Component { id: instancePage; InstancePage { shell: window } }
    Component { id: settingsPage; SettingsPage { shell: window } }

    LiveLog { id: liveLog; shell: window; transientParent: window }

    NativeDialogs.FolderDialog {
        id: gameFolder
        title: window.trKey("dialog.choose")
        onAccepted: window.backend.add_directory(selectedFolder)
    }
    function addGame() { gameFolder.open() }

    Dialog {
        id: productDialog
        property string path
        anchors.centerIn: parent
        width: Math.min(420, window.width - 32)
        title: window.trKey("instance.game")
        modal: true
        onAccepted: window.backend.add_manual_product(path, productChoice.currentIndex)
        ComboBox {
            id: productChoice
            model: ["Age of History 3", "Age of History 2 DE"]
        }
        footer: DialogButtonBox {
            Button { text: window.trKey("button.add"); DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole }
            Button { text: window.trKey("button.cancel"); DialogButtonBox.buttonRole: DialogButtonBox.RejectRole }
        }
    }
    Dialog {
        id: aboutDialog
        anchors.centerIn: parent
        modal: true
        title: window.trKey("about.title")
        width: Math.min(460, window.width - 32)
        contentItem: Label {
            width: aboutDialog.width - aboutDialog.leftPadding - aboutDialog.rightPadding
            text: window.trKey("about.manager_version").replace("%1", window.backend.version)
                  + "\n" + window.trKey("about.description")
            textFormat: Text.PlainText
            wrapMode: Text.WrapAnywhere
        }
        footer: DialogButtonBox {
            Button {
                text: window.trKey("about.sponsor")
                DialogButtonBox.buttonRole: DialogButtonBox.ActionRole
                onClicked: window.backend.open_url("https://rf-library.aoh.moe/zh-cn/zan-zhu-ming-dan")
            }
            Button {
                text: window.trKey("button.ok")
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
    }
    Dialog {
        id: notice
        property string message
        anchors.centerIn: parent
        title: window.title
        modal: true
        width: Math.min(460, window.width - 32)
        contentItem: Label {
            width: notice.width - notice.leftPadding - notice.rightPadding
            text: notice.message
            textFormat: Text.PlainText
            wrapMode: Text.WrapAnywhere
        }
        footer: DialogButtonBox {
            Button { text: window.trKey("button.ok"); DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole }
        }
    }
    Dialog {
        id: updateDialog
        property string latestVersion
        property string url: "https://finality.aoh.moe"
        anchors.centerIn: parent
        modal: true
        title: window.trKey("update.title")
        width: Math.min(460, window.width - 32)
        contentItem: Label {
            width: updateDialog.width - updateDialog.leftPadding - updateDialog.rightPadding
            text: window.trKey("update.message").replace("%s", updateDialog.latestVersion).replace("%s", window.backend.version)
            textFormat: Text.PlainText
            wrapMode: Text.WrapAnywhere
        }
        onAccepted: window.backend.open_url(updateDialog.url)
        footer: DialogButtonBox {
            Button {
                text: window.trKey("update.later")
                DialogButtonBox.buttonRole: DialogButtonBox.RejectRole
            }
            Button {
                text: window.trKey("update.open")
                DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole
            }
        }
    }
    Dialog {
        id: confirmation
        property string message
        property var callback
        anchors.centerIn: parent
        modal: true
        width: Math.min(460, window.width - 32)
        contentItem: Label {
            width: confirmation.width - confirmation.leftPadding - confirmation.rightPadding
            text: confirmation.message
            textFormat: Text.PlainText
            wrapMode: Text.WrapAnywhere
        }
        onAccepted: callback()
        footer: DialogButtonBox {
            Button { text: window.trKey("button.ok"); DialogButtonBox.buttonRole: DialogButtonBox.AcceptRole }
            Button { text: window.trKey("button.cancel"); DialogButtonBox.buttonRole: DialogButtonBox.RejectRole }
        }
    }
}
