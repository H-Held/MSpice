# SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
# Copyright 2026 The LoHuWiKa Authors
# Golden data generator (R2): links the C++ engine library unchanged. See ../README.md.
cmake_minimum_required(VERSION 3.21)
project(LoHuWiKaGolden LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

if(NOT CMAKE_BUILD_TYPE AND NOT CMAKE_CONFIGURATION_TYPES)
  set(CMAKE_BUILD_TYPE Release CACHE STRING "Build type" FORCE)
endif()

# LoHuWiKa#009 R4: maths of engine and generator through lohuwika-math. The C ABI static library
# comes from gen/mathlib (`cargo build --release`, on Windows with
# `--target x86_64-pc-windows-gnu`, see ../README.md). gen/math_override.cpp maps the C names
# (exp, log, ...) to it; -fno-builtin keeps the compiler from folding or inlining them. The
# engine sources stay unchanged.
set(LOHUWIKA_MATH_CAPI "" CACHE FILEPATH "Static library liblohuwika_math_capi.a of gen/mathlib")
if(NOT LOHUWIKA_MATH_CAPI OR NOT EXISTS "${LOHUWIKA_MATH_CAPI}")
  message(FATAL_ERROR "LOHUWIKA_MATH_CAPI must name liblohuwika_math_capi.a (see ../README.md)")
endif()
foreach(fn exp log log1p pow sin cos atan tanh sinh cosh cbrt)
  add_compile_options(-fno-builtin-${fn})
endforeach()
if(WIN32)
  # native-static-libs of the Rust std (cargo rustc -- --print native-static-libs);
  # synchronization: WaitOnAddress/WakeByAddress* (LoHuWiKa#009 R6, MSYS2 UCRT64).
  set(LOHUWIKA_MATH_NATIVE ws2_32 userenv ntdll bcrypt dbghelp synchronization)
else()
  set(LOHUWIKA_MATH_NATIVE pthread dl m)
endif()

# Engine sources are taken from the engine/ directory next to this project (not copied).
set(LOHUWIKA_ENGINE_DIR "${CMAKE_CURRENT_SOURCE_DIR}/../../engine" CACHE PATH "C++ engine root")
set(LOHUWIKA_BUILD_TESTS OFF CACHE BOOL "" FORCE)
set(LOHUWIKA_BUILD_BENCHMARKS OFF CACHE BOOL "" FORCE)
add_subdirectory(${LOHUWIKA_ENGINE_DIR} engine EXCLUDE_FROM_ALL)

add_executable(golden_gen golden_gen.cpp math_override.cpp)
target_link_libraries(golden_gen PRIVATE lohuwika_core "${LOHUWIKA_MATH_CAPI}" ${LOHUWIKA_MATH_NATIVE})

add_executable(bench_time bench_time.cpp math_override.cpp)
target_link_libraries(bench_time PRIVATE lohuwika_core "${LOHUWIKA_MATH_CAPI}" ${LOHUWIKA_MATH_NATIVE})

# C++ command line tool for the CLI goldens (engine target `lohuwika_cli`, output `lohuwika`),
# with the same maths routing.
target_sources(lohuwika_cli PRIVATE ${CMAKE_CURRENT_SOURCE_DIR}/math_override.cpp)
target_link_libraries(lohuwika_cli PRIVATE "${LOHUWIKA_MATH_CAPI}" ${LOHUWIKA_MATH_NATIVE})
