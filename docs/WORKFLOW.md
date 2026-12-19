# From an idea to a motion guide

[README](../README.md) · [Watch upstream's C++ tutorial](https://www.youtube.com/watch?v=ezoixH2YtUQ) · [Copy the WHITEOUT examples](upstream/WHITEOUT.md)

Adapted from [upstream's WORKFLOW.md](https://github.com/cth9191/cpp-motion-guide/blob/59217c675c8528a8ebcd5c2c71b4d9f5f5cad00d/WORKFLOW.md) (MIT, Chase AI). The commands are this project's Rust commands; the video-model advice is upstream's.

Start with [setup](SETUP.md). Use a coding assistant that can edit files and run local commands. The sample scenes run locally. A separate video model produces the finished film.

## 1. Write the shot list

[Watch this step at 4:31](https://www.youtube.com/watch?v=ezoixH2YtUQ&t=271s)

Pick a detail you want the viewer to notice and decide when they should notice it. In a snowstorm, for example, an empty patch of white can become an eye. Keep the camera still while the weather changes.

```text
Turn my idea into a shot list. Start with the table and wait before coding.

Idea: [one or two sentences]
Location, time and weather: [setting]
Subjects and their real sizes: [subjects]
Length: [seconds] at 24 fps. Number of shots: [count]

For each shot give the start time, end time, frame count, camera position,
lens in mm, camera movement, action and what the viewer learns.
Time the cuts in whole frames. Check that the total is exact.
Put the camera somewhere a crew could put it. Give large subjects a familiar
object for scale. Flag what the greybox cannot show, such as blowing snow.
```

For a 25-second movie at 24 fps, the rows must add up to **600 frames**. Give a reveal enough time for both the empty view and the discovery.

## 2. Build the greybox

[Watch this step at 5:51](https://www.youtube.com/watch?v=ezoixH2YtUQ&t=351s)

Open the extracted folder in your coding assistant. Paste [`PROMPT.txt`](../PROMPT.txt) and add your approved shot list. Start with the simplest shapes that tell you where to look.

- Watch the MP4 at normal speed with the sound off. Can you follow the action?
- Run `target/release/motion-guide stills FILE.mp4` and look at the first, middle and last frames of the important shots, and both sides of cuts.
- Change one thing at a time. For example, keep the framing and let the eye turn before the head. A separate red disc makes the direction easy to see.
- Preview one shot with `target/release/motion-guide render my-film --shot 4`. Substitute your film name and an existing shot number. Re-export the full guide once you like the change.

## 3. Create the look independently

[Watch this step at 8:07](https://www.youtube.com/watch?v=ezoixH2YtUQ&t=487s)

Use your preferred image tool. Each reference should answer one question. Make a consistent character sheet, a separate creature or object sheet, then an empty location. Add an insert only if the detail matters to the story. Save them in upload order.

```text
A single wide photograph of [place], seen from [height and lens].
[One object] occupies [part of frame]. Leave [area] empty.
The light comes from [source]. Describe what falls into shadow.
[Two specific surface details]. [Weather and visibility].
```

Use text and selected appearance references for these images. Leave the blockout out of the image prompt so a placeholder sphere can become a living eye. Reuse the minimum earlier references needed for continuity.

## 4. Give each input a job

[Watch this step at 9:13](https://www.youtube.com/watch?v=ezoixH2YtUQ&t=553s)

Choose a video model that accepts a motion reference alongside still images. Check its file limits, reference labels, duration and current price. HappyWan through Higgsfield was used for the example. Another model may require shorter clips or different labels.

You can upload through a supported video interface. If you want your assistant to handle the uploads, follow the [Higgsfield connection guide](https://higgsfield.ai/creator-hub/help-center/integrations/how-do-i-connect-higgsfield-to-ai-agent). Confirm the correct account, model and quote before generating. This project has no cloud connection.

```text
[GOAL]
A [length] film about [subject, action, outcome].

[REFERENCES]
@video1 gives the cuts, framing, camera travel, distances and major beats.
Use the rough shapes as position markers. Create natural new movement.
@image1 defines [subject and materials].
@image2 defines [other subject].
@image3 defines [location, weather and light].
Add a line for each remaining input and explain the guide's colour key.

[CONTINUITY]
Keep [subject count, relative sizes, screen direction and fixed landmarks].

[TIMED SHOTS]
Paste the approved time ranges. Say what changes and what stays fixed.

[VISUAL STYLE]
Describe the light, colour, surfaces and camera behaviour.

[AUDIO]
List the few sounds that matter and when they enter.

[EXCLUSIONS]
List only specific failures to avoid, such as an extra cut or duplicated subject.

[MAINTAIN CONSISTENCY]
Check subject identity, screen position and cut timing against the references.
```

## 5. Render a draft and fix the weak shot

[Watch this step at 10:30](https://www.youtube.com/watch?v=ezoixH2YtUQ&t=630s)

Start with one low-resolution draft. Compare the cut points and the story against your guide before paying for more. Ask for the current credit estimate first. Keep local preparation and cloud generation separate.

If an eye is visible too early, take an empty opening frame and the revealed closing frame. Use a model that supports both endpoints. Ask for a short, continuous shot with a fixed foreground. Let snow thin gradually until the pupil becomes clear. Cut the best section into the draft.

For a timing change, adjust the film file for that shot and use the short export as the new motion reference. Lock the edit before final delivery. Upscaling keeps an approved sequence of frames. A fresh high-resolution generation can change the performance, so review it again.

[Watch WHITEOUT at 13:41](https://www.youtube.com/watch?v=ezoixH2YtUQ&t=821s) · [Compare the earlier Three.js workflow](https://www.youtube.com/watch?v=a23gfI0mVqw)
