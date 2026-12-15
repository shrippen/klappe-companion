import QtQuick

// The heavy pages, made once after the start and pushed again and again (NF-08): making a page
// of 30 to 100 items on a tap took 0.3 s on the desktop and seconds on a phone. They are
// incubated one by one in the idle time after the start, hidden in `pool`. A tap on a page still
// being made or waiting finishes it at once and keeps it (`hurry`); only a page that failed is
// made from its file.
// The day page (StartPage) is kept too: on the Pixel 4 pushing the kept one took 61 to 122 ms,
// making it each time 584 to 824 ms. It is warmed with the first
// project's newest day (`warm()`: cells built, `opened` false) and enters nothing until opened.
// The project page is kept and warmed the same way.
//
//   start  ──► [mod/StartPage] ─► [mod/ProjectPage] ─► [mod/TemplatePage] ─► [mod/FieldPage]   (one each, in pool)
//   open(name, props): props set on the page, page.reuse() reads its data, push the item
//
// A page is named by its path under app/qml ("mod/TemplatePage"). Each module's entry in
// Main.qml lists the pages to keep (`preload`: name, props, and `warm` for the first draw).
QtObject {
    id: cache

    // A hidden item that holds the pages until they are pushed.
    required property Item pool
    // Measures a push from the call to the first frame (NF-08).
    required property Timing timing
    // The window's pages. Not asked of an item in a page: a part made in the pool keeps the missing
    // stack it found there (QA Q4-01).
    required property var stack
    // Where a page with `inLayer` is shown instead (PageLayer).
    required property var layer

    // The pages to keep: [{ name, props, warm }], made in this order.
    required property var specs

    readonly property var items: ({})
    readonly property var inUse: ({})
    // The specs of the pages not kept yet, by name, and the running incubators, by name.
    readonly property var pending: ({})
    readonly property var making: ({})
    property var warmed: []
    property var queue: []
    // Hides the pool again once the warm pages have been drawn.
    readonly property Timer cool: Timer {
        interval: 800
        onTriggered: {
            cache.pool.visible = false
            cache.settled = true
        }
    }
    // Every page of the start is kept and warm.
    property bool settled: false

    // A popped page stays in Kirigami's column, shown off to the side; pushed again from there
    // its first frame took 200 ms on the Pixel 4 (the same page from the hidden pool: 50 ms).
    // So it goes back to the pool once the pop is over.
    readonly property Timer park: Timer {
        interval: 600
        onTriggered: {
            for (const name in cache.items) {
                if (!cache.inUse[name] && cache.items[name].parent !== cache.pool) {
                    cache.items[name].parent = cache.pool
                }
            }
        }
    }

    // Known from the start: a page opened before `preload` is kept too. The camera page must
    // never be thrown away (see there).
    Component.onCompleted: {
        for (const spec of cache.specs) {
            cache.pending[spec.name] = spec
        }
    }

    function preload() {
        cache.queue = cache.specs.slice()
        cache.warmed = cache.specs.filter(spec => spec.warm).map(spec => spec.name)
        cache.next()
    }

    function next() {
        // A page a tap made already is not made again.
        while (cache.queue.length > 0 && !(cache.queue[0].name in cache.pending)) {
            cache.queue.shift()
        }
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
        if (!(spec.name in cache.pending)) {
            cache.next()
            return
        }
        if (comp.status !== Component.Ready) {
            console.warn("PageCache:", comp.errorString())
            cache.next()
            return
        }
        const made = comp.incubateObject(cache.pool, spec.props, Qt.Asynchronous)
        const finish = () => {
            delete cache.making[spec.name]
            if (made.status === Component.Ready) {
                cache.items[spec.name] = made.object
                delete cache.pending[spec.name]
            }
            cache.next()
        }
        if (made.status === Component.Loading) {
            cache.making[spec.name] = made
            made.onStatusChanged = status => {
                if (status !== Component.Loading) {
                    finish()
                }
            }
            return
        }
        finish()
    }

    // A tap on a page that is not kept yet: the one being made is finished now, one still queued
    // or loading is made now and kept, so no second one is made from the file.
    function hurry(name) {
        const made = cache.making[name]
        if (made) {
            made.forceCompletion()
            return
        }
        const spec = cache.pending[name]
        if (!spec) {
            return
        }
        const comp = Qt.createComponent(Qt.resolvedUrl("../" + name + ".qml"))
        const page = comp.status === Component.Ready ? comp.createObject(cache.pool, spec.props) : null
        if (!page) {
            console.warn("PageCache:", comp.errorString())
            return
        }
        cache.items[name] = page
        delete cache.pending[name]
    }

    // The kept page for `name` (finished now if still being made), set up with `props`; null if it
    // is already on the stack or could not be made.
    function take(name, props) {
        if (!cache.items[name] && !cache.inUse[name]) {
            cache.hurry(name)
        }
        const page = cache.items[name]
        if (!page || cache.inUse[name]) {
            return null
        }
        cache.give(page, props)
        cache.timing.lap("push:" + name, "reused")
        return page
    }

    // Sets the page's properties and has it read them anew.
    function give(page, props) {
        for (const key in props) {
            page[key] = props[key]
        }
        page.reuse()
    }

    // Pushes the page (kept one if there is, else made from its file).
    function open(name, props) {
        const what = "push:" + name
        // The caller may have begun before its bridge call.
        if (!(what in cache.timing.pending)) {
            cache.timing.begin(what)
        }
        // A page after the current one (side by side in a wide window, or just closed by the
        // system's back) goes first, as the push would do anyway: else a kept page counts as in
        // use and is made anew.
        const stack = cache.stack
        if (stack.currentIndex < stack.depth - 1) {
            stack.pop(stack.currentItem)
        }
        // The kept page is on top already: a second tap before its page was drawn changes
        // nothing; another entry (a project opened from a project's page) is shown in place,
        // as if the page was closed and opened again.
        const top = cache.items[name]
        if (cache.inUse[name] && (stack.currentItem === top || cache.layer.page === top)) {
            if (Object.keys(props).some(key => top[key] !== props[key])) {
                top.released?.()
                cache.give(top, props)
            }
            return
        }
        const page = cache.take(name, props)
        cache.timing.lap(what, "take")
        // Below the layer a page of the stack would open unseen.
        if (!page?.inLayer) {
            cache.layer.close()
        }
        if (!page) {
            stack.push(Qt.resolvedUrl("../" + name + ".qml"), props)
            cache.timing.lap(what, "pushed")
            return
        }
        cache.inUse[name] = true
        if (page.inLayer) {
            cache.layer.show(page)
        } else {
            stack.push(page)
        }
        cache.timing.lap(what, "pushed")
    }

    // The stack let go of `page` (popped): it can be taken again.
    function release(page) {
        for (const name in cache.items) {
            if (cache.items[name] === page) {
                cache.inUse[name] = false
                cache.park.restart()
                page.released?.()
            }
        }
    }
}
