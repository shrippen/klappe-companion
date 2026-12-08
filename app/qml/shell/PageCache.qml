import QtQuick
import org.kde.kirigami as Kirigami

// The heavy pages, made once after the start and pushed again and again (NF-08): making a page
// of 30 to 100 items on a tap took 0.3 s on the desktop and seconds on a phone. They are
// incubated one by one in the idle time after the start, hidden in `pool`. A tap before one is
// ready makes it from its file as before.
// The day page (StartPage) is kept too: on the Pixel 4 pushing the kept one took 61 to 122 ms,
// making it each time 584 to 824 ms. It is warmed with the first
// project's newest day (`warm()`: cells built, `opened` false) and enters nothing until opened.
// The settings are not kept either: they hold the last backup and import, and are made fast.
//
//   start  ──► [mod/StartPage] ─► [mod/TemplatePage] ─► [mod/FieldPage]   (one each, in pool)
//   open(from, name, props): props set on the page, page.reuse() reads its data, push the item
//
// A page is named by its path under app/qml ("mod/TemplatePage"). Each module's entry in
// Main.qml lists the pages to keep (`preload`: name, props, and `warm` for the first draw).
QtObject {
    id: cache

    // A hidden item that holds the pages until they are pushed.
    required property Item pool
    // Measures a push from the call to the first frame (NF-08).
    required property Timing timing

    readonly property var items: ({})
    readonly property var inUse: ({})
    property var warmed: []
    property var queue: []
    // Hides the pool again once the warm pages have been drawn.
    readonly property Timer cool: Timer {
        interval: 800
        onTriggered: cache.pool.visible = false
    }

    // `specs`: [{ name, props, warm }], kept in this order.
    function preload(specs) {
        cache.queue = specs
        cache.warmed = specs.filter(spec => spec.warm).map(spec => spec.name)
        cache.next()
    }

    function next() {
        if (cache.queue.length === 0) {
            cache.warm()
            return
        }
        const spec = cache.queue.shift()
        const comp = Qt.createComponent(Qt.resolvedUrl("../" + spec.name + ".qml"), Component.Asynchronous)
        if (comp.status === Component.Loading) {
            comp.statusChanged.connect(() => cache.build(spec, comp))
            return
        }
        cache.build(spec, comp)
    }

    // The first show of a page builds its scene graph (about 0.4 s for the template). Done here
    // once, out of sight beside the window, it is not paid on the tap. A page with `warm()` reads
    // its own data without being opened, else `reuse()`.
    function warm() {
        cache.pool.visible = true
        for (const name of cache.warmed) {
            const page = cache.items[name]
            if (page && !cache.inUse[name]) {
                page.width = cache.pool.width
                page.height = cache.pool.height
                page.warm ? page.warm() : page.reuse()
            }
        }
        cache.cool.start()
    }

    function build(spec, comp) {
        if (comp.status === Component.Loading) {
            return
        }
        if (comp.status !== Component.Ready) {
            console.warn("PageCache:", comp.errorString())
            cache.next()
            return
        }
        const made = comp.incubateObject(cache.pool, spec.props, Qt.Asynchronous)
        const finish = () => {
            if (made.status === Component.Ready) {
                cache.items[spec.name] = made.object
            }
            cache.next()
        }
        if (made.status === Component.Loading) {
            made.onStatusChanged = status => {
                if (status !== Component.Loading) {
                    finish()
                }
            }
            return
        }
        finish()
    }

    // The kept page for `name`, set up with `props`; null if it is not ready or already on the stack.
    function take(name, props) {
        const page = cache.items[name]
        if (!page || cache.inUse[name]) {
            return null
        }
        for (const key in props) {
            page[key] = props[key]
        }
        page.reuse()
        return page
    }

    // Pushes the page after `from` (kept one if there is, else made from its file).
    function open(from, name, props) {
        const what = "push:" + name
        // The caller may have begun before its bridge call.
        if (!(what in cache.timing.pending)) {
            cache.timing.begin(what)
        }
        const page = cache.take(name, props)
        cache.timing.lap(what, "take")
        if (!page) {
            from.Kirigami.PageStack.push(Qt.resolvedUrl("../" + name + ".qml"), props)
            cache.timing.lap(what, "pushed")
            return
        }
        cache.inUse[name] = true
        from.Kirigami.PageStack.push(page)
        cache.timing.lap(what, "pushed")
    }

    // The stack let go of `page` (popped): it can be taken again.
    function release(page) {
        for (const name in cache.items) {
            if (cache.items[name] === page) {
                cache.inUse[name] = false
                page.released?.()
            }
        }
    }
}
