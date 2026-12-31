# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [1.1.1](https://github.com/Dr-Emann/mac-stat/compare/v1.1.0...v1.1.1) - 2026-12-28

### Other

- simplify catalogue macros, section views, and selection checks
- simplify section mapping, metadata validation, and bulk iteration
- simplify catalogue and selection macros and replace test helpers

## [1.1.0](https://github.com/Dr-Emann/mac-stat/compare/v1.0.0...v1.1.0) - 2026-12-27

### Added

- read strings as bytes without searching for NULs

### Fixed

- let views of any selection be shared between threads
- hide attributes after missing Finder information in bulk reads
- check the returned set before removing attributes from it
- reject selections that claim attributes or a kind they lack
- accept an attribute's marks in any order

### Other

- expect the compiler errors of Rust 1.101
- write out the section view types instead of using a macro
- rename Slot to SlotContents
- size buffers by the limit of each attribute
- use one set of terms for entries, slots, and attributes
- describe hard links, allocation, and side effects of setting
- lay out entries with structs generated from the catalogue
