# Subhoofer as a WCLAP, see docs/nih-plug.md in circuit-forge
cmake_minimum_required(VERSION 3.25)
project(subhoofer VERSION 2.2.3 LANGUAGES C CXX ASM)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)
set(CIRCUIT_FORGE "${CMAKE_CURRENT_LIST_DIR}/../../circuit-forge" CACHE PATH "circuit-forge checkout")
include("${CIRCUIT_FORGE}/cmake/circuit-forge-nih.cmake")

set(BUNDLE "${CMAKE_BINARY_DIR}/subhoofer.wclap")
set(RUST LIBRARY Subhoofer PLUGIN "${CMAKE_CURRENT_LIST_DIR}/..")
add_executable(subhoofer)
if(EMSCRIPTEN)
    circuit_forge_nih_editor(subhoofer BUNDLE "${BUNDLE}" ${RUST})
else()
    circuit_forge_nih_module(subhoofer BUNDLE "${BUNDLE}" ${RUST})
endif()
