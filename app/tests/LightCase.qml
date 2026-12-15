import QtQuick
import QtTest
import QtQuick.Controls
import Companion.Bridge
import Companion.Platform
import Kante

// What the light module's tests share: the app started on the doubles, the way to the meter, and
// finding things on its page.
TestCase {
    width: 420
    height: 800
    when: windowShown

    property var win: null

    function measured(notes) {
        return JSON.stringify({ stops: Array(768).fill(0.1), columns: 32, tolerance: 1 / 3, profile: Array(32).fill({ low: -0.4, mid: 0, high: 0.3 }),
            even: "84 %", even_tier: "check", low: "−0,9", high: "+0,4", key: "−0,7", key_tier: "good", notes: notes })
    }

    function home(extra) {
        return JSON.stringify(Object.assign({ distance: "", distance_note: "", card: "", done: 0, items: [], asks: false,
            checks: [{ id: "folds", name: "Stoff ohne Falten", done: false }] }, extra))
    }

    function init() {
        Shell.homeProjects = []
        Light.calls = []
        Light.failKey = ""
        Light.homeJson = home({})
        Light.measureJson = measured([])
        Light.responseJson = JSON.stringify({ usable: true, note: "" })
        FixedCamera.calls = []
        FixedCamera.locked = false
        FixedCamera.error = ""
        FixedCamera.available = true
        Light.lookValue = { greenscreen: true, frame_on: true, frame_ratio: 2.39, legend: true, wave_opacity: 1, view: "false_color",
            fill: false, false_template: "arri", green_template: "wall", wave_mode: "luma", green_wave: "wall", scope_gain: false,
            scope_bright: false, scope_skin: true, scope_targets: true, mono: "luma" }
        Light.bandsValue = []
        Light.lutsValue = []
        Light.chainValue = null
        FixedCamera.traces = ({})
        Platform.felt = []
        Light.looks = 0
        win = null
        const comp = Qt.createComponent("../qml/Main.qml")
        compare(comp.status, Component.Ready, comp.errorString())
        win = createTemporaryObject(comp, null)
        win.show()
        tryVerify(() => win.visible, 2000)
        tryVerify(() => win.pages.settled, 45000)
    }

    function cleanup() {
        Shell.templates = ({})
        if (!win) {
            return
        }
        while (win.pageStack.depth > 1) {
            win.pageStack.pop()
        }
    }

    function find(name) {
        return findChild(win.pageStack.currentItem, name)
    }

    // The camera page of the module, from its tile.
    function openCamera() {
        const tile = findChild(win.pageStack.get(0), "toolTile")
        // The start page has slid back in and stands.
        tryVerify(() => {
            const left = win.pageStack.get(0).mapToItem(null, 0, 0).x
            wait(30)
            return left === 0 && win.pageStack.get(0).mapToItem(null, 0, 0).x === 0
        }, 3000)
        mouseClick(tile)
        tryCompare(win.pageStack.currentItem, "objectName", "measurePage", 2000)
    }

    // What was kept, behind the button beside the shutter.
    function openHome() {
        openCamera()
        find("keptButton").clicked()
        tryVerify(() => win.pageStack.currentItem === win.pages.items["licht/ListPage"], 2000)
    }

    function openMeter() {
        openCamera()
        waitForRendering(win.contentItem)
    }

    function texts(name) {
        const found = []
        const walk = item => {
            for (const child of item.children) {
                if (child.objectName === name) {
                    found.push(child.text)
                }
                walk(child)
            }
        }
        walk(win.pageStack.currentItem)
        return found
    }

    function measuring() {
        openMeter()
        FixedCamera.locked = true
        FixedCamera.frame("f1")
    }

    function visibleNamed(name) {
        const found = []
        const walk = item => {
            for (const child of item.children) {
                if (child.objectName === name && child.visible) {
                    found.push(child)
                }
                walk(child)
            }
        }
        walk(win.pageStack.currentItem)
        return found
    }

    function over(a, b) {
        const p = a.mapToItem(null, 0, 0)
        const q = b.mapToItem(null, 0, 0)
        return p.x < q.x + b.width && q.x < p.x + a.width && p.y < q.y + b.height && q.y < p.y + a.height
    }

    // The words on the controls as the German catalogue has them: what fits depends on them (the
    // double answers with the keys).
    readonly property var words: ({
        "ui.light.even": "in ±⅓ Blende",
        "ui.light.range": "Von %1 bis %2",
        "ui.light.key": "Wand gegen Graukarte",
        "ui.light.tool.frame": "Rahmen",
        "ui.light.tool.legend": "Legende",
        "ui.light.tool.through": "Bild dahinter",
        "ui.light.tool.gain": "2×",
        "ui.light.tool.bright": "Hell",
        "ui.light.tool.skin": "Hautlinie",
        "ui.light.tool.targets": "Ziele",
        "ui.light.mono.luma": "Luma",
        "ui.light.mono.red": "R",
        "ui.light.mono.green": "G",
        "ui.light.mono.blue": "B",
        "ui.light.tool.lut": "LUT",
        "ui.light.template.wall": "Wand in Blenden",
        "ui.camera.open": "OPEN",
        "ui.camera.fill": "FILL",
        "ui.light.short.false_color": "FLSCLR",
        "ui.light.short.picture": "IMG",
        "ui.light.short.mono": "S/W",
        "ui.light.short.wave": "WVFRM",
        "ui.light.short.scope": "VCTSCP",
        "ui.light.short.card": "Karte",
        "ui.camera.exposure": "BEL",
        "ui.light.short.relock": "Neu",
        "ui.light.short.greenscreen": "GRNSCR"
    })

    function sizes() {
        // The Pixel 4, on its side with and without its status bar, and upright.
        return [{ tag: "lying", width: 829, height: 392 }, { tag: "lying, low", width: 829, height: 338 },
                { tag: "upright", width: 392, height: 829 }]
    }

    function hold(data) {
        Shell.templates = words
        win.width = 420
        win.height = 800
        waitForRendering(win.contentItem)
        measuring()
        win.width = data.width
        win.height = data.height
        waitForRendering(win.contentItem)
    }

    function openSheet() {
        find("gearButton").clicked()
        tryVerify(() => findChild(win.Overlay.overlay, "sheetTabs"), 2000)
        waitForRendering(win.contentItem)
        return win.Overlay.overlay
    }
}
