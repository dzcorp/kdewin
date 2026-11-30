import QtQuick
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents3

// Show more or less: points down, turns up once open.
PlasmaComponents3.ToolButton {
    id: chevron

    property bool open
    property bool animated: true

    implicitWidth: 24
    implicitHeight: 24
    display: PlasmaComponents3.AbstractButton.IconOnly
    text: open ? i18n("Show less") : i18n("Show more")
    PlasmaComponents3.ToolTip.text: text
    PlasmaComponents3.ToolTip.visible: hovered

    contentItem: Item {
        Kirigami.Icon {
            anchors.centerIn: parent
            width: 16
            height: 16
            source: "go-down-symbolic"
            isMask: true
            color: Kirigami.Theme.textColor
            rotation: chevron.open ? 180 : 0
            Behavior on rotation {
                enabled: chevron.animated
                NumberAnimation { duration: lt.motionSlowMs; easing.type: Easing.InOutCubic }
            }
        }
    }
}
