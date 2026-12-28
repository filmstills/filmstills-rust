# Changelog

## 0.1.3

API 1.10.1: up to 3 parallel downloads of images 960 px and wider per account.

- `download()` tries again, like any other request, when a download is refused because too many run at once, when the site is busy, and when the connection breaks. Before, it failed at the first refusal. The same link is used, so it is not another download of your plan.
- The error of a refused download has the code and the message of the answer.

## 0.1.2

API 1.10.0: what your account has left.

- New method `limits()`: how many calls, searches, searches by image and by dialogue, downloads and clips of your plan are used and left, and when each resets. It is free and works when the quota is used up. In `limit`, `None` means no limit and 0 means not in your plan.

## 0.1.1

API 1.9.0: who is in the shot.

- New method `frame_with(id, FrameOptions)`: `faces` adds `people`, where each face is, and `names` also adds the actor and the character. Names have a daily limit: past it `person` is `None`, `named` is true and `people_note` says so.
- New option `actor` in `SearchOptions` and `FilmFramesOptions`: only shots with this actor, by name or slug. Only on Pro ×10, otherwise the API answers 403 `actor_filter_not_in_plan`.

## 0.1.0

First version: every method of API 1.8.2.
