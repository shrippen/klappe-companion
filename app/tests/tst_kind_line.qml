import QtQuick
import QtTest
import "../qml/shell/data.js" as Data

// QA Q3-06: the kind of a template row reads as words, no "=".
TestCase {
    name: "KindLine"

    function test_words_joined_by_a_dot() {
        const field = { required: true, carry: true, kind_text: "Zahl" }
        compare(Data.kindLine(field, "Pflicht", "Übernahme"), "Pflicht · Übernahme · Zahl")
    }

    function test_only_the_kind_when_nothing_applies() {
        compare(Data.kindLine({ required: false, carry: false, kind_text: "Text" }, "Pflicht", "Übernahme"), "Text")
    }

    function test_the_check_it_waits_for_comes_last() {
        const field = { required: true, carry: false, kind_text: "Zahl", shown_with: "nur mit Stativ" }
        compare(Data.kindLine(field, "Pflicht", "Übernahme"), "Pflicht · Zahl · nur mit Stativ")
    }
}
