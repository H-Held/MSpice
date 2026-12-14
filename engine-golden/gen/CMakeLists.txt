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

# Engine sources are taken from the engine/ directory next to this project (not copied).
set(LOHUWIKA_ENGINE_DIR "${CMAKE_CURRENT_SOURCE_DIR}/../../engine" CACHE PATH "C++ engine root")
set(LOHUWIKA_BUILD_TESTS OFF CACHE BOOL "" FORCE)
set(LOHUWIKA_BUILD_BENCHMARKS OFF CACHE BOOL "" FORCE)
add_subdirectory(${LOHUWIKA_ENGINE_DIR} engine EXCLUDE_FROM_ALL)

add_executable(golden_gen golden_gen.cpp)
target_link_libraries(golden_gen PRIVATE lohuwika_core)

add_executable(bench_time bench_time.cpp)
target_link_libraries(bench_time PRIVATE lohuwika_core)
