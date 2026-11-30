import QtQuick

// The fields of one entity as a model that is changed in place: a row that stays is updated,
// never rebuilt, so a field the person is typing in keeps its focus when the view is read again.
// Each row holds the field's id and its view as JSON (a ListModel would turn lists into models).
QtObject {
    id: sync

    readonly property ListModel model: ListModel {}

    // rows: the fields as the bridge gives them, each with an `id`.
    function update(rows) {
        const list = sync.model
        for (let i = 0; i < rows.length; ++i) {
            const json = JSON.stringify(rows[i])
            let at = -1
            for (let j = i; j < list.count; ++j) {
                if (list.get(j).fid === rows[i].id) {
                    at = j
                    break
                }
            }
            if (at < 0) {
                list.insert(i, { fid: rows[i].id, json: json })
                continue
            }
            if (at !== i) {
                list.move(at, i, 1)
            }
            if (list.get(i).json !== json) {
                list.setProperty(i, "json", json)
            }
        }
        while (list.count > rows.length) {
            list.remove(list.count - 1)
        }
    }
}
