import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents3

// App header of a notification group: show all of the app's notifications or fewer again, or clear them at once.
Item {
    id: header

    required property var model
    readonly property bool expanded: model?.groupExpanded ?? false
    readonly property int hidden: model?.groupHidden ?? 0
    readonly property bool expandable: hidden > 0 || expanded
    // Off while the pinned copy switches groups, so nothing animates on the swap.
    property bool animated: true
    // "+N" keeps its number while it fades out on expanding.
    property int shownHidden: hidden

    signal toggleRequested()
    signal clearRequested()

    onHiddenChanged: if (hidden > 0) shownHidden = hidden

    // Room for the divider above every group but the first; it eases away when a group becomes first.
    property real gap: model?.firstGroup ? 0 : 9
    Behavior on gap { NumberAnimation { duration: lt.motionSlowMs; easing.type: Easing.InOutCubic } }

    implicitHeight: 44 + gap

    HoverHandler { id: hover }
    TapHandler {
        enabled: header.expandable
        onTapped: header.toggleRequested()
    }

    Rectangle {
        opacity: header.gap / 9
        anchors { left: parent.left; right: parent.right; top: parent.top; leftMargin: 8; rightMargin: 8; topMargin: 4 }
        height: 1
        color: lt.divider
    }

    RowLayout {
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: 12; rightMargin: 4 }
        height: 44
        spacing: 8

        Kirigami.Icon {
            roundToIconSize: false
            Layout.preferredWidth: 16
            Layout.preferredHeight: 16
            source: header.model?.groupIcon || "dialog-information"
        }
        PlasmaComponents3.Label {
            Layout.fillWidth: true
            text: header.model?.groupName || i18n("Other")
            elide: Text.ElideRight
            font.pixelSize: lt.typeCaption[0]
        }
        PlasmaComponents3.Label {
            visible: opacity > 0
            opacity: header.hidden > 0 && !header.expanded ? 1 : 0
            Behavior on opacity {
                enabled: header.animated
                NumberAnimation { duration: lt.motionFastMs }
            }
            text: "+" + header.shownHidden
            color: lt.textSecondary
            font.pixelSize: lt.typeCaption[0]
        }
        Chevron {
            visible: header.expandable
            open: header.expanded
            animated: header.animated
            onClicked: header.toggleRequested()
        }
        PlasmaComponents3.ToolButton {
            Layout.preferredWidth: 24
            Layout.preferredHeight: 24
            opacity: hover.hovered || activeFocus ? 1 : 0.6
            Behavior on opacity {
                enabled: header.animated
                NumberAnimation { duration: lt.motionFasterMs }
            }
            icon.name: "window-close-symbolic"
            display: PlasmaComponents3.AbstractButton.IconOnly
            text: i18n("Clear group")
            PlasmaComponents3.ToolTip.text: text
            PlasmaComponents3.ToolTip.visible: hovered
            onClicked: header.clearRequested()
        }
    }
}
