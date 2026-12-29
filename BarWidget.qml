import QtQuick

Item {
  id: root

  property var bar: null
  property string moduleName: ""
  property var settings: null

  readonly property string label: root.setting("label", "Omabinder")
  readonly property string tooltip: root.setting("tooltip", "Open Omabinder")
  readonly property string clickCommand: root.setting("onClick", "omabinder")
  readonly property bool showIcon: root.settingBool("showIcon", true)
  readonly property bool vertical: root.bar ? root.bar.vertical === true : false
  readonly property int barSize: root.bar ? Number(root.bar.barSize) : 26
  readonly property int iconSize: Math.max(14, root.barSize - 6)
  readonly property bool iconVisible: root.showIcon && appIcon.status !== Image.Error

  function setting(key: string, fallback: string): string {
    const value = root.settings ? root.settings[key] : undefined
    return value === undefined || value === null ? fallback : String(value)
  }

  function settingBool(key: string, fallback: bool): bool {
    const value = root.settings ? root.settings[key] : undefined
    return value === undefined || value === null ? fallback : Boolean(value)
  }

  implicitWidth: root.vertical ? root.barSize : (root.iconVisible ? root.iconSize + 10 : labelText.implicitWidth + 15)
  implicitHeight: root.vertical ? (root.iconVisible ? root.iconSize + 10 : labelText.implicitHeight + 12) : root.barSize

  Image {
    id: appIcon

    anchors.centerIn: parent
    width: root.iconSize
    height: root.iconSize
    fillMode: Image.PreserveAspectFit
    smooth: true
    mipmap: true
    source: Qt.resolvedUrl("share/omabinder.png")
    visible: root.iconVisible
  }

  Text {
    id: labelText

    anchors.centerIn: parent
    color: root.bar ? root.bar.foreground : "white"
    font.family: root.bar ? root.bar.fontFamily : "monospace"
    font.pixelSize: 12
    text: root.label
    visible: !root.iconVisible
  }

  MouseArea {
    anchors.fill: parent
    hoverEnabled: true

    onClicked: {
      if (root.bar && root.clickCommand)
        root.bar.run(root.clickCommand)
    }
    onEntered: {
      if (root.bar && root.tooltip)
        root.bar.showTooltip(root, root.tooltip)
    }
    onExited: {
      if (root.bar)
        root.bar.hideTooltip(root)
    }
  }
}
