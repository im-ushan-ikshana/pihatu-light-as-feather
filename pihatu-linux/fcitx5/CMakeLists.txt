cmake_minimum_required(VERSION 3.16)
project(fcitx5-pihatu VERSION 0.1.1 LANGUAGES CXX)

find_package(Fcitx5Core 5.0 REQUIRED)
include(GNUInstallDirs)

set(PIHATU_ROOT "${CMAKE_CURRENT_SOURCE_DIR}/../..")
set(PIHATU_FFI_LIBRARY "${PIHATU_ROOT}/target/release/libpihatu_ffi.a" CACHE FILEPATH
    "Static library built by: cargo build --release -p pihatu-ffi")

add_library(pihatu MODULE engine.cpp)
target_compile_features(pihatu PRIVATE cxx_std_17)
target_compile_options(pihatu PRIVATE -Wall -Wextra)
target_include_directories(pihatu PRIVATE "${PIHATU_ROOT}/pihatu-ffi/include")
# Keeps the Rust symbols to ourselves: every Fcitx5 addon lives in the same process.
target_link_options(pihatu PRIVATE -Wl,--exclude-libs,ALL)
target_link_libraries(pihatu PRIVATE Fcitx5::Core "${PIHATU_FFI_LIBRARY}")

install(TARGETS pihatu DESTINATION "${CMAKE_INSTALL_LIBDIR}/fcitx5")
install(FILES addon.conf DESTINATION "${CMAKE_INSTALL_DATADIR}/fcitx5/addon" RENAME pihatu.conf)
install(FILES inputmethod.conf DESTINATION "${CMAKE_INSTALL_DATADIR}/fcitx5/inputmethod"
        RENAME pihatu.conf)
install(FILES "${PIHATU_ROOT}/assets/pihatu.svg"
        DESTINATION "${CMAKE_INSTALL_DATADIR}/icons/hicolor/scalable/apps")
