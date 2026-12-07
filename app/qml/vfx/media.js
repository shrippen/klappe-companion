.pragma library

// Names the VFX module's photos and voice notes share. The platform's Capture knows no module:
// it hands back the opaque `owner` it was given, here "vfx:<id of the take or splat>", so that a
// module's keeper takes only its own.

const MODULE = "vfx"
const PHOTO = "photo"
const VOICE = "voice"

function ownerKey(id) {
    return MODULE + ":" + id
}

// The id of the take or splat in an owner of this module; "" for another module's.
function ownerId(key) {
    const prefix = MODULE + ":"
    return key.startsWith(prefix) ? key.substring(prefix.length) : ""
}
