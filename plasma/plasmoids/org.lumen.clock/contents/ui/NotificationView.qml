pragma ComponentBehavior: Bound
import QtQuick
import org.kde.kirigami as Kirigami
import org.kde.plasma.components as PlasmaComponents3
import org.lumen.notifications as Lumen

// Notification Center rows: app headers and their notifications.
// Rows animate their own height instead of using ListView transitions, which leave rows stranded, overlapping or
// half faded when changes interrupt each other. Removed rows stay listed while they animate out (the model keeps
// them as `leaving`), so the view lays out every row on every frame.
Item {
    id: view

    readonly property bool animated: root.expanded
    // Rows, including those animating out.
    readonly property int rows: list.count
    readonly property int headerExtent: 44
    // Rows going out jump to their end instead of animating.
    property bool instant: false

    // The group of the row at the top keeps its header pinned there; the next group's header pushes it out.
    property Item pinnedRow: null
    property real pinnedY: 0
    property bool pinnedSwitch: false
    readonly property real pinnedBottom: pinnedRow ? pinnedY + headerExtent : 0

    implicitHeight: list.contentHeight + list.bottomMargin

    onAnimatedChanged: {
        if (animated) {
            measured = false;
            measure.restart();
        } else {
            swap.stop();
            stage.opacity = 1;
        }
    }

    Binding {
        target: center
        property: "linger"
        value: view.animated ? lt.motionFastMs + lt.motionSlowMs + 100 : 0
    }

    // Groups show more than their three cards while the list has room. A typical card is the mean of those on
    // screen, measured once per opening so the share can't swing back and forth; before any, a title line and two
    // body lines.
    property real cardMeasure: 0
    property bool measured
    Timer {
        id: measure
        interval: 300
        onTriggered: {
            const cards = Array.from(list.contentItem.children).filter(d => d.leave && !d.out && d.reveal === 1 && d.kind !== Lumen.NotificationList.Header);
            if (view.measured || !view.animated || cards.length === 0) {
                return;
            }
            view.measured = true;
            const mean = Math.ceil(cards.reduce((sum, d) => sum + d.height, 0) / cards.length);
            if (Math.abs(mean - view.cardMeasure) > view.cardMeasure / 10) {
                view.cardMeasure = mean;
            }
        }
    }
    FontMetrics {
        id: titleMetrics
        font.pixelSize: lt.typeBody[0]
    }
    FontMetrics {
        id: bodyMetrics
        font: Kirigami.Theme.defaultFont
    }
    Binding {
        target: center
        property: "space"
        value: Math.max(0, list.height - list.bottomMargin)
    }
    Binding {
        target: center
        property: "headerExtent"
        value: view.headerExtent + 9
    }
    Binding {
        target: center
        property: "cardExtent"
        value: view.cardMeasure > 0 ? view.cardMeasure : Math.ceil(58 + titleMetrics.height + 2 * bodyMetrics.height)
    }

    // Rows of `group` (all rows if empty) animate out, then `action` removes them.
    function leave(group: string, action) {
        const rows = Array.from(list.contentItem.children).filter(d => d.leave && !d.out && (group === "" || d.groupKey === group));
        if (!animated || rows.length === 0) {
            action();
            return;
        }
        if (pinnedRow && (group === "" || pinnedRow.groupKey === group)) {
            pinOut.restart();
        }
        rows.forEach((d, i) => d.leave(i === 0 ? action : null));
    }

    function clearGroup(group: string) {
        leave(group, () => {
            center.closeGroup(group);
            Lumen.NotificationStore.removeGroup(group);
        });
    }

    function positionViewAtBeginning() {
        list.positionViewAtBeginning();
    }

    // Collapsing from the pinned header fades the list through to the group's top, already folded: the cards on
    // screen are about to go, and the group's first cards are above them.
    function toggleGroup(group: string, expand: bool, pinned: bool) {
        if (expand || !pinned) {
            center.setExpanded(group, expand);
        } else if (animated) {
            swap.group = group;
            swap.restart();
        } else {
            foldToTop(group);
        }
    }

    function foldToTop(group: string) {
        instant = true;
        center.setExpanded(group, false);
        instant = false;
        list.forceLayout();
        const row = center.headerRow(group);
        if (row < 0) {
            return;
        }
        list.positionViewAtIndex(row, ListView.Beginning);
        const header = list.itemAtIndex(row);
        if (header) {
            // The header itself meets the top, not the divider above it.
            const end = list.originY + list.contentHeight + list.bottomMargin - list.height;
            list.contentY = Math.max(list.originY, Math.min(header.y + header.height - headerExtent, end));
        }
    }

    SequentialAnimation {
        id: swap
        property string group
        NumberAnimation { target: stage; property: "opacity"; to: 0; duration: lt.motionFastMs; easing.type: lt.easingAccel }
        ScriptAction { script: view.foldToTop(swap.group) }
        NumberAnimation { target: stage; property: "opacity"; to: 1; duration: lt.motionNormalMs; easing.type: lt.easingDecel }
    }

    function updatePinned() {
        const top = list.indexAt(0, list.contentY);
        const row = top >= 0 ? list.itemAtIndex(top) : null;
        // A header row pins once its header (below the divider) starts to scroll off.
        const pinned = row && row.leaving !== true
            && (row.kind !== Lumen.NotificationList.Header || row.y + row.height - headerExtent < list.contentY - 0.5) ? row : null;
        if (pinned) {
            let y = 0;
            for (let i = top + 1; i < list.count; ++i) {
                const next = list.itemAtIndex(i);
                if (!next || next.y - list.contentY >= headerExtent) {
                    break;
                }
                if (next.kind === Lumen.NotificationList.Header) {
                    y = Math.min(0, next.y - list.contentY - headerExtent);
                    break;
                }
            }
            pinnedY = y;
        }
        if (pinned?.groupKey !== pinnedRow?.groupKey) {
            pinnedSwitch = true;
            pinOut.stop();
            pin.x = 0;
            pin.opacity = 1;
            Qt.callLater(() => view.pinnedSwitch = false);
        }
        pinnedRow = pinned;
    }

    // New arrivals wait while the pointer is over the list, so nothing shifts under it.
    HoverHandler { id: listHover }
    Binding {
        target: center
        property: "frozen"
        value: listHover.hovered && root.expanded
    }

    Item {
        id: stage
        anchors.fill: parent

        PlasmaComponents3.ScrollView {
            anchors.fill: parent
            PlasmaComponents3.ScrollBar.horizontal.policy: PlasmaComponents3.ScrollBar.AlwaysOff

            ListView {
                id: list
                model: center
                clip: true
                bottomMargin: 4
                boundsBehavior: Flickable.StopAtBounds

                onContentYChanged: view.updatePinned()
                onContentHeightChanged: {
                    view.updatePinned();
                    if (!view.measured) {
                        measure.restart();
                    }
                }
                onHeightChanged: view.updatePinned()

                // Roles are required properties: unlike `model`, they keep their values while a removed row animates out.
                delegate: Item {
                    id: entry

                    required property int index
                    required property var kind
                    required property var groupKey
                    required property var groupHidden
                    required property var groupExpanded
                    required property var groupName
                    required property var groupIcon
                    required property var firstGroup
                    required property var notificationId
                    required property var key
                    required property var type
                    required property var summary
                    required property var body
                    required property var image
                    required property var iconName
                    required property var applicationName
                    required property var applicationIconName
                    required property var desktopEntry
                    required property var created
                    required property var updated
                    required property var jobState
                    required property var percentage
                    required property var suspendable
                    required property var killable
                    required property var actionNames
                    required property var actionLabels
                    required property var hasDefaultAction
                    required property var hasReplyAction
                    required property var replyActionLabel
                    required property var replyPlaceholderText
                    required property var configurable
                    required property var configureActionLabel
                    required property var closable
                    required property var resident
                    required property var leaving
                    required property var unread

                    property real reveal: 1
                    // Closed by the user: swipes out while still listed, then the close runs.
                    property bool closing
                    property var pendingAction: null
                    readonly property bool out: leaving === true || closing
                    // The part under the pinned header, which shows instead.
                    readonly property real cut: view.pinnedBottom > 0 ? Math.max(0, Math.min(height, view.pinnedBottom - y + list.contentY)) : 0

                    function leave(action) {
                        if (!out) {
                            pendingAction = action ?? null;
                            closing = true;
                        }
                    }
                    function finished() {
                        const action = pendingAction;
                        pendingAction = null;
                        action?.();
                        if (closing) {
                            restoreCheck.start();
                        }
                    }

                    width: ListView.view.width - ListView.view.leftMargin - ListView.view.rightMargin
                    height: Math.round(body.implicitHeight * reveal)
                    enabled: !out

                    onOutChanged: {
                        if (out) {
                            enter.stop();
                            if (view.instant) {
                                reveal = 0;
                                body.opacity = 0;
                            } else {
                                (closing ? swipe : fold).start();
                            }
                        } else {
                            swipe.stop();
                            fold.stop();
                            body.x = 0;
                            enter.start();
                        }
                    }
                    Component.onCompleted: {
                        if (out) {
                            reveal = 0;
                            body.opacity = 0;
                        }
                    }
                    ListView.onAdd: {
                        if (view.animated && !out) {
                            reveal = 0;
                            body.opacity = 0;
                            enter.start();
                        }
                    }

                    // Seen once at least half of it stayed on screen while the Notification Center is open.
                    readonly property bool onScreen: view.animated && !out && reveal === 1
                        && Math.min(y + height, ListView.view.contentY + ListView.view.height) - Math.max(y, ListView.view.contentY) >= height / 2
                    Timer {
                        interval: 400
                        running: entry.unread === true && entry.onScreen
                        onTriggered: center.markSeen(entry.index)
                    }

                    // The close did nothing (the row is neither leaving nor gone): bring it back.
                    Timer {
                        id: restoreCheck
                        interval: 300
                        onTriggered: if (entry.closing && entry.leaving !== true) entry.closing = false
                    }

                    // Height changes resize the popup each frame, and Plasma may commit its size and position a frame
                    // apart: an even curve keeps every step, and so any mismatch, a few pixels.
                    ParallelAnimation {
                        id: enter
                        NumberAnimation { target: entry; property: "reveal"; to: 1; duration: lt.motionSlowMs; easing.type: Easing.InOutCubic }
                        NumberAnimation { target: body; property: "opacity"; to: 1; duration: lt.motionNormalMs; easing.type: lt.easingDecel }
                    }
                    // Collapsed or closed elsewhere: folds away in one motion, like it came.
                    ParallelAnimation {
                        id: fold
                        NumberAnimation { target: entry; property: "reveal"; to: 0; duration: lt.motionSlowMs; easing.type: Easing.InOutCubic }
                        NumberAnimation { target: body; property: "opacity"; to: 0; duration: lt.motionNormalMs; easing.type: lt.easingAccel }
                    }
                    SequentialAnimation {
                        id: swipe
                        ParallelAnimation {
                            NumberAnimation { target: body; property: "x"; to: entry.width; duration: lt.motionFastMs; easing.type: lt.easingAccel }
                            NumberAnimation { target: body; property: "opacity"; to: 0; duration: lt.motionFastMs; easing.type: lt.easingAccel }
                        }
                        NumberAnimation { target: entry; property: "reveal"; to: 0; duration: lt.motionSlowMs; easing.type: Easing.InOutCubic }
                        ScriptAction { script: entry.finished() }
                    }

                    Item {
                        y: entry.cut
                        width: parent.width
                        height: Math.max(0, parent.height - entry.cut)
                        clip: entry.cut > 0 || entry.reveal < 1

                        Loader {
                            id: body
                            y: -entry.cut
                            width: parent.width
                            sourceComponent: entry.kind === Lumen.NotificationList.Header ? groupHeader : notification
                        }
                    }

                    Component {
                        id: groupHeader
                        GroupHeader {
                            model: entry
                            onToggleRequested: view.toggleGroup(entry.groupKey, !entry.groupExpanded, false)
                            onClearRequested: view.clearGroup(entry.groupKey)
                        }
                    }
                    Component {
                        id: notification
                        NotificationItem {
                            model: entry
                            row: entry.index
                        }
                    }
                }
            }
        }

        GroupHeader {
            id: pin
            width: list.width
            y: view.pinnedY
            visible: view.pinnedRow !== null
            model: view.pinnedRow
            gap: 0
            animated: !view.pinnedSwitch
            onToggleRequested: view.toggleGroup(pin.model.groupKey, !pin.model.groupExpanded, true)
            onClearRequested: view.clearGroup(pin.model.groupKey)

            // Rows under it are cut off: they must not take hover or clicks either.
            HoverHandler { blocking: true }
            MouseArea {
                anchors.fill: parent
                z: -1
            }
        }
        ParallelAnimation {
            id: pinOut
            NumberAnimation { target: pin; property: "x"; to: pin.width; duration: lt.motionFastMs; easing.type: lt.easingAccel }
            NumberAnimation { target: pin; property: "opacity"; to: 0; duration: lt.motionFastMs; easing.type: lt.easingAccel }
        }
    }
}
