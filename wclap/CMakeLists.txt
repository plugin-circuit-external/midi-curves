# MIDI Curves as a WCLAP, see docs/nih-plug.md in circuit-forge
cmake_minimum_required(VERSION 3.25)
project(midi-curves VERSION 0.2.0 LANGUAGES C CXX ASM)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)
set(CIRCUIT_FORGE "${CMAKE_CURRENT_LIST_DIR}/../../circuit-forge" CACHE PATH "circuit-forge checkout")
include("${CIRCUIT_FORGE}/cmake/circuit-forge-nih.cmake")

set(BUNDLE "${CMAKE_BINARY_DIR}/midi-curves.wclap")
set(RUST LIBRARY vst_midi_curves PLUGIN "${CMAKE_CURRENT_LIST_DIR}/..")
add_executable(midi-curves)
if(EMSCRIPTEN)
    circuit_forge_nih_editor(midi-curves BUNDLE "${BUNDLE}" ${RUST})
else()
    circuit_forge_nih_module(midi-curves BUNDLE "${BUNDLE}" ${RUST})
endif()
