# Klappe Companion: QML shell (Kirigami + Kante) around the Rust bridge (crates/bridge).
cmake_minimum_required(VERSION 3.24)
project(klappe_companion LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

find_package(Qt6 6.10 REQUIRED COMPONENTS Core Gui Qml Quick QuickControls2 QuickDialogs2)
find_package(KF6Kirigami REQUIRED)
# The WebDAV password in the system's keystore (app/platform).
find_package(Qt6Keychain REQUIRED)
# Qt Network: whether the device is online (QNetworkInformation) and, on the desktop, the
# system's certificates; Android asks AndroidCAStore for those.
find_package(Qt6 6.10 REQUIRED COMPONENTS Network)
# The microphone for voice notes (app/platform/capture.cpp) and the previews, each a QML
# VideoOutput. On Android its Android backend, without FFmpeg (android/build.gradle).
find_package(Qt6 6.10 REQUIRED COMPONENTS Multimedia)
qt_standard_project_setup(REQUIRES 6.10)

# Rust bridge as a static library with its QML module Companion.Bridge.
include(FetchContent)
FetchContent_Declare(CxxQt
    GIT_REPOSITORY https://github.com/KDAB/cxx-qt-cmake.git
    GIT_TAG 0.10.0)
FetchContent_MakeAvailable(CxxQt)

# cxx-qt reads Qt's headers through qmake; on Android the target kit's qmake, not the host's.
get_target_property(QMAKE Qt6::qmake IMPORTED_LOCATION)
if(ANDROID)
    set(Rust_CARGO_TARGET aarch64-linux-android)
    set(QMAKE "${QT6_INSTALL_PREFIX}/${QT6_INSTALL_BINS}/qmake")
endif()
cxx_qt_import_crate(
    MANIFEST_PATH ${CMAKE_CURRENT_SOURCE_DIR}/../crates/bridge/Cargo.toml
    CRATES companion_bridge
    QMAKE ${QMAKE}
    QT_MODULES Qt::Core Qt::Gui Qt::Qml Qt::Quick)
cxx_qt_import_qml_module(companion_bridge_qml
    URI "Companion.Bridge"
    SOURCE_CRATE companion_bridge)

# OS access (folders, share, save/import) as the QML module Companion.Platform.
qt_add_qml_module(companion_platform
    URI Companion.Platform
    VERSION 1.0
    STATIC
    SOURCES platform/platform.h platform/platform.cpp platform/capture.h platform/capture.cpp platform/photo_turn.h
        platform/photo_camera.h platform/photo_camera.cpp platform/screen.h
        platform/camera_hold.h platform/camera_picture.h platform/camera_picture.cpp
        platform/fixed_camera.h platform/fixed_camera.cpp platform/camera_device.h platform/camera_device.cpp
        platform/meter_flow.h platform/meter_flow.cpp platform/sensor_light.h platform/traces.h platform/traces.cpp
        platform/trace_provider.h platform/trace_provider.cpp platform/trace_worker.h platform/paths.h
        platform/permission.h platform/permission.cpp platform/question_turn.h
        platform/position.h platform/position.cpp
        platform/finder.h platform/finder.cpp platform/finder_device.h platform/lens_choice.h platform/lens_choice.cpp
        platform/picture_turn.h)
target_include_directories(companion_platform PRIVATE platform)   # the generated registration includes <platform.h>
target_link_libraries(companion_platform PRIVATE Qt6::Core Qt6::Qml Qt6Keychain::Qt6Keychain Qt6::Network Qt6::Multimedia Qt6::Gui Qt6::Quick)
if(ANDROID)
    # The system's camera, held at a fixed exposure (camera_device.cpp).
    target_link_libraries(companion_platform PRIVATE camera2ndk mediandk)
    # The Sucher's cameras: camera2, every lens (finder_device.h).
    target_sources(companion_platform PRIVATE platform/finder_device_android.cpp
        platform/android_camera.h platform/android_camera.cpp platform/camera_stream.h platform/camera_stream.cpp
        platform/camera_thread.h platform/lent_picture.h platform/lent_picture.cpp)
else()
    # The Sucher's cameras elsewhere: Qt Multimedia (finder_device.h).
    target_sources(companion_platform PRIVATE platform/finder_device_qt.cpp)
    # Runs with every build: whose photo comes and when its camera stops.
    add_executable(photo_turn_test tests/photo_turn_test.cpp)
    target_include_directories(photo_turn_test PRIVATE platform)
    target_link_libraries(photo_turn_test PRIVATE Qt6::Core)
    add_custom_command(TARGET photo_turn_test POST_BUILD COMMAND photo_turn_test)
    # And how the light meter finds its exposure.
    add_executable(meter_flow_test tests/meter_flow_test.cpp platform/meter_flow.cpp)
    target_include_directories(meter_flow_test PRIVATE platform)
    add_custom_command(TARGET meter_flow_test POST_BUILD COMMAND meter_flow_test)
    # And when the light meter's camera runs.
    add_executable(camera_hold_test tests/camera_hold_test.cpp)
    target_include_directories(camera_hold_test PRIVATE platform)
    add_custom_command(TARGET camera_hold_test POST_BUILD COMMAND camera_hold_test)
    # And that its pictures are shown without a copy, and orders to it hold nobody up.
    add_executable(lent_picture_test tests/lent_picture_test.cpp platform/lent_picture.cpp)
    target_include_directories(lent_picture_test PRIVATE platform)
    target_link_libraries(lent_picture_test PRIVATE Qt6::Multimedia)
    add_custom_command(TARGET lent_picture_test POST_BUILD COMMAND lent_picture_test)
    add_executable(camera_thread_test tests/camera_thread_test.cpp)
    target_include_directories(camera_thread_test PRIVATE platform)
    target_link_libraries(camera_thread_test PRIVATE Qt6::Core)
    add_custom_command(TARGET camera_thread_test POST_BUILD COMMAND camera_thread_test)
    # And when Android's question for a permission is over.
    add_executable(question_turn_test tests/question_turn_test.cpp)
    target_include_directories(question_turn_test PRIVATE platform)
    add_custom_command(TARGET question_turn_test POST_BUILD COMMAND question_turn_test)
    # And which of the phone's cameras the viewfinder takes for a focal length.
    add_executable(lens_choice_test tests/lens_choice_test.cpp platform/lens_choice.cpp)
    target_include_directories(lens_choice_test PRIVATE platform)
    add_custom_command(TARGET lens_choice_test POST_BUILD COMMAND lens_choice_test)
    # And how far the Sucher's picture is turned for the person.
    add_executable(picture_turn_test tests/picture_turn_test.cpp)
    target_include_directories(picture_turn_test PRIVATE platform)
    target_link_libraries(picture_turn_test PRIVATE Qt6::Core)
    add_custom_command(TARGET picture_turn_test POST_BUILD COMMAND picture_turn_test)
    # And the light meter's picture: its curve, grid and size.
    add_executable(camera_picture_test tests/camera_picture_test.cpp platform/camera_picture.cpp)
    target_include_directories(camera_picture_test PRIVATE platform)
    target_link_libraries(camera_picture_test PRIVATE Qt6::Multimedia)
    add_custom_command(TARGET camera_picture_test POST_BUILD COMMAND camera_picture_test)
    # And the waveform and vectorscope of a picture.
    add_executable(traces_test tests/traces_test.cpp platform/traces.cpp)
    target_include_directories(traces_test PRIVATE platform)
    target_link_libraries(traces_test PRIVATE Qt6::Gui)
    add_custom_command(TARGET traces_test POST_BUILD COMMAND traces_test)
endif()

qt_add_executable(companion main.cpp)
qt_add_qml_module(companion
    URI Companion
    VERSION 1.0
    QML_FILES
        qml/Main.qml
        qml/shell/ViewSheet.qml
        qml/shell/ViewTools.qml
        qml/shell/FrameChoice.qml
        qml/shell/LutSection.qml
        qml/shell/ChoiceList.qml
        qml/shell/ModeChoice.qml
        qml/shell/views.js
        qml/shell/AboutPage.qml
        qml/shell/AppSettings.qml
        qml/shell/AccountPage.qml
        qml/shell/AddDialog.qml
        qml/shell/BottomBar.qml
        qml/shell/CameraFrame.qml
        qml/shell/LivePage.qml
        qml/shell/ConfirmDialog.qml
        qml/shell/ContentsLines.qml
        qml/shell/CutButton.qml
        qml/shell/data.js
        qml/shell/exposure.js
        qml/shell/FolderPage.qml
        qml/shell/KlappeSync.qml
        qml/shell/LicencePage.qml
        qml/shell/NextcloudLogin.qml
        qml/shell/ScopeLine.qml
        qml/shell/Secret.qml
        qml/shell/HoldButton.qml
        qml/shell/ImportDialog.qml
        qml/shell/JoinOffers.qml
        qml/shell/KeyboardSpace.qml
        qml/shell/NameDialog.qml
        qml/shell/PageCache.qml
        qml/shell/PageLayer.qml
        qml/shell/PageToast.qml
        qml/shell/StillCard.qml
        qml/shell/PictureGrid.qml
        qml/shell/PictureStrip.qml
        qml/shell/PictureTile.qml
        qml/shell/PictureViewer.qml
        qml/shell/ZoomPicture.qml
        qml/shell/ProjectAdd.qml
        qml/shell/ProjectChoicePage.qml
        qml/shell/ProjectsPage.qml
        qml/shell/Reread.qml
        qml/shell/SaveWhileTyping.qml
        qml/shell/SectionCard.qml
        qml/shell/SectionHead.qml
        qml/shell/SettingsPage.qml
        qml/shell/SideMenu.qml
        qml/shell/ShareActions.qml
        qml/shell/ShellPage.qml
        qml/shell/SyncStatus.qml
        qml/shell/Timing.qml
        qml/shell/TrashPage.qml
        qml/licht/AnalysisView.qml
        qml/licht/CheckList.qml
        qml/licht/CheckSheet.qml
        qml/licht/KeptView.qml
        qml/licht/ListPage.qml
        qml/licht/MeasurementPage.qml
        qml/licht/ChecksPage.qml
        qml/licht/OwnTemplatePage.qml
        qml/licht/PicturePage.qml
        qml/licht/LightSettings.qml
        qml/licht/MeasurePage.qml
        qml/licht/stops.js
        qml/licht/WallColor.qml
        qml/licht/WallLine.qml
        qml/licht/WallValues.qml
        qml/sucher/FinderPage.qml
        qml/sucher/FinderSettings.qml
        qml/sucher/FootChoice.qml
        qml/sucher/FormatChoice.qml
        qml/sucher/LensChoice.qml
        qml/sucher/MatchTools.qml
        qml/sucher/MissingView.qml
        qml/sucher/lenses.js
        qml/sucher/ListPage.qml
        qml/sucher/PlacePage.qml
        qml/sucher/StillPage.qml
        qml/vfx/CameraPage.qml
        qml/vfx/CellFrame.qml
        qml/vfx/CheckCell.qml
        qml/vfx/ChipLabel.qml
        qml/vfx/ChoiceCell.qml
        qml/vfx/ClosePage.qml
        qml/vfx/DayPage.qml
        qml/vfx/DayShotCard.qml
        qml/vfx/DistanceCell.qml
        qml/vfx/EntryList.qml
        qml/vfx/ExportPane.qml
        qml/vfx/FieldList.qml
        qml/vfx/FieldPage.qml
        qml/vfx/FieldsModel.qml
        qml/vfx/FilterCell.qml
        qml/vfx/FilterListPage.qml
        qml/vfx/FilterList.qml
        qml/vfx/FilterPage.qml
        qml/vfx/LensCell.qml
        qml/vfx/LensDialog.qml
        qml/vfx/LensListPage.qml
        qml/vfx/LensList.qml
        qml/vfx/LensPage.qml
        qml/vfx/media.js
        qml/vfx/MediaKeeper.qml
        qml/vfx/MediaStrip.qml
        qml/vfx/NewSetupSheet.qml
        qml/vfx/NumberCell.qml
        qml/vfx/OpenPane.qml
        qml/vfx/PairCell.qml
        qml/vfx/ProjectPage.qml
        qml/vfx/ProjectSettings.qml
        qml/vfx/SplatPane.qml
        qml/vfx/StartPage.qml
        qml/vfx/SuggestionBar.qml
        qml/vfx/TakeListPage.qml
        qml/vfx/TakePane.qml
        qml/vfx/TemplatePage.qml
        qml/vfx/TextCell.qml
        qml/vfx/WhoLine.qml
        qml/vfx/TimeCell.qml
        qml/vfx/TimeDialog.qml
        qml/vfx/VfxPage.qml
        qml/vfx/YesNoCell.qml)

# Kante (scripts/sync-kante.sh) as the QML module "Kante" in the resources.
file(GLOB_RECURSE KANTE_FILES RELATIVE ${CMAKE_CURRENT_SOURCE_DIR} CONFIGURE_DEPENDS qml/Kante/*)
qt_add_resources(companion "kante"
    PREFIX "/qt/qml/Kante"
    BASE qml/Kante
    FILES ${KANTE_FILES})

target_link_libraries(companion PRIVATE
    Qt6::Quick Qt6::QuickControls2 Qt6::QuickDialogs2 Qt6::Multimedia KF6::Kirigami
    companion_bridge_qml companion_platformplugin)

# Internal demo (Studio Weber data, screenshots only). Never in published builds, so never on
# Android: scripts/check-no-demo.sh checks every package.
option(COMPANION_DEMO "Include the internal demo mode (development only)" OFF)
if(COMPANION_DEMO)
    if(ANDROID)
        message(FATAL_ERROR "COMPANION_DEMO is for screenshots on the desktop; never build it for Android")
    endif()
    target_compile_definitions(companion PRIVATE COMPANION_DEMO)
    target_sources(companion PRIVATE demo/demo.cpp demo/demo.h)
endif()

if(ANDROID)
    set_target_properties(companion PROPERTIES
        QT_ANDROID_PACKAGE_SOURCE_DIR "${CMAKE_CURRENT_SOURCE_DIR}/android"
        QT_ANDROID_PACKAGE_NAME "io.github.shrippen.KlappeCompanion"
        QT_ANDROID_VERSION_NAME "0.1.0"
        QT_ANDROID_VERSION_CODE "100"
        QT_ANDROID_MIN_SDK_VERSION "29"
        QT_ANDROID_TARGET_SDK_VERSION "35"
        QT_ANDROID_COMPILE_SDK_VERSION "36"
        QT_ANDROID_SDK_BUILD_TOOLS_REVISION "36.0.0"
        # Libraries compressed in the APK and extracted at install: a smaller download.
        QT_ANDROID_LEGACY_PACKAGING TRUE)

    # Kirigami's QML plugin needs libomp.so from the NDK.
    file(GLOB LIBOMP "${ANDROID_NDK}/toolchains/llvm/prebuilt/linux-x86_64/lib/clang/*/lib/linux/aarch64/libomp.so")
    set_target_properties(companion PROPERTIES QT_ANDROID_EXTRA_LIBS "${LIBOMP}")

    get_filename_component(KF6_QML_DIR "${KF6Kirigami_DIR}/../../qml" ABSOLUTE)
    set_property(TARGET companion APPEND PROPERTY QT_QML_IMPORT_PATH "${KF6_QML_DIR}")
endif()
