# Retrospective

## Cause

Tabs checked the old value and wrote the journal separately. Export trusted the open tab. Nomie can reuse an ID for different notes. The importer treated them as one, resumed old timer starts and expected plain numbers. The macOS workflow assumed only one app bundle existed.

## Why nothing caught it

The tests used one window, identical duplicates and short numeric notes. A clean build lacked the cached template app. A successful import count also said little about the totals.

## What we changed

Both platforms compare and write atomically. The platform contract races two writes. Browser tests cover two tabs and a fresh restore. Rust checks imported identities, survey defaults and totals. The preview separates conflicts from skips, offers timer choices and limits shareable diagnostics to counts.

The macOS check reads the executable name from Tymeit's bundle. With both app names present, the old check reproduced the failure. The new one verified the ad hoc signature and both architectures. Local HTTP cache access and disk image creation failed in the development environment. CI still checks launch and packaging.

## Specs and decisions

Corrected. The journal spec now covers concurrent saves, current exports, legacy records and incoming timer starts. The platform and core decisions still apply.
