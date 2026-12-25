# Changelog

## 0.1.1

API 1.9.0: who is in the shot.

- New method `frame_with(id, FrameOptions)`: `faces` adds `people`, where each face is, and `names` also adds the actor and the character. Names have a daily limit: past it `person` is `None`, `named` is true and `people_note` says so.
- New option `actor` in `SearchOptions` and `FilmFramesOptions`: only shots with this actor, by name or slug. Only on Pro ×10, otherwise the API answers 403 `actor_filter_not_in_plan`.

## 0.1.0

First version: every method of API 1.8.2.
