# WHITEOUT prompts

[Get the starter](README.md) · [Watch the tutorial](https://www.youtube.com/watch?v=ezoixH2YtUQ) · [See the final film](https://www.youtube.com/watch?v=ezoixH2YtUQ&t=821s)

I used a rough C++ video to plan the camera moves and cuts, then gave HappyWan nine images to show what the world should look like. The final film runs 25 seconds.

Copy a template and fill in the brackets. Open any **WHITEOUT** example to see what I used. Bring your own images and motion guide.

[Shot list](#1-shot-list) · [C++ guide](#2-motion-guide) · [Images](#3-reference-images) · [HappyWan](#4-happywan) · [Two fixes](#5-fixing-one-shot)

## 1. Shot list

Give this to your coding assistant before it starts building the scene.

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

<details>
<summary>WHITEOUT · Final shot list, 11 shots at 24 fps</summary>

We cut the original twelfth shot to hold the wide view longer. The replacement for shot 4 starts eight frames earlier than the base prompt.

| Shot | Seconds | Frames | Camera | Action |
| --- | --- | ---: | --- | --- |
| 1. Glass | 0–2.83 | 68 | 100 mm, nearly still | A jet crosses the reflection of a small fire in the soldier’s visor. Its sound arrives late. |
| 2. On the ice | 2.83–5.33 | 60 | 70 mm, creep forward near the ground | The wreck and the seated soldier occupy the right side. Hold open space in the blowing snow to the left. |
| 3. A small sound | 5.33–6.67 | 32 | 20 mm beside the boot | One loose track link falls, strikes the ice and settles. The wind drops. |
| **4. Clearing snow** | **6.67–8.79** | **51** | **40 mm, locked near the ice** | **Start with empty snow. As it thins, a curved edge appears, then red fibers, then a dark pupil already looking at the soldier. Keep the wreck still.** |
| 5. Chin up | 8.79–9.63 | 20 | 100 mm, tight profile | The soldier lifts his chin and freezes. Another engine approaches. |
| 6. The crossing | 9.63–11.92 | 55 | 40 mm, repeat shot 4 | A second jet crosses the eye. The iris moves before the head follows. |
| 7. Beneath the wreck | 11.92–14.13 | 53 | 22 mm, low with a slight roll | Snow falls away from the lower rim of the eye. A long arm rises through the cloud. |
| 8. The bank | 14.13–16.33 | 53 | 24 mm, travel behind the jet | Bank under the fingers. They close behind the tail and the valley opens ahead. |
| 9. Flash | 16.33–17.21 | 21 | 38 mm, travel beside the lead vehicle | The tracks grind the ice to powder. A flash fills the left side. |
| 10. Relief | 17.21–19.63 | 58 | 38 mm, tilt up past the column | More vehicles appear through the haze. The creature turns its attention away from the man. |
| 11. Far shore | 19.63–25 | 129 | 85 to 74 mm, continuous pullback | The burning wreck becomes a speck. The head barely moves. Two glances, then the eye looks at us. End on the widest frame. |

</details>

## 2. Motion guide

**Using the current starter?** Copy the [Mac and Windows prompt](README.md#direct-your-own-film) and add your shot list. The same prompt works on either platform.

The original Windows prompt from the walkthrough is below.

```text
I have a Windows C++ camera guide installed in this folder. Read README.md, films/starter/film.cpp and engine/scene.hpp. Keep the renderer, build helper and starter unchanged.

Use my brief below to build a new native 3D motion guide. Create a new film with python guide.py --new followed by a unique lowercase film name. Put the scene in that film folder. Use simple shapes for blocking. Make the camera, cut timing, scale and direction clear. Keep the silhouettes legible at a small size. Plan the cuts in whole frames. Give the body, head, and eyes separate motion when the action calls for it.

Run python guide.py followed by the film name. Check the actual encoded movie at the start, middle and end of each shot, and on both sides of each cut. Fix any issues and render again. Include the final MP4 path, cut list, code and an exact command to replay it. Report elapsed authoring time separately from the export timing in the render JSON. This is a local guide. Leave cloud generation for a separate request.

My brief goes here.
```

For the [speed comparison](BENCHMARK.md), I gave C++, Three.js and Blender the same 12-shot brief and one revision. These are the two prompts from that test.

<details>
<summary>WHITEOUT · Original 12-shot benchmark brief</summary>

```text
# WHITEOUT | Grey-box animation brief

Make a 3D grey-box animatic and render a silent MP4. A video model will replace the shapes and surfaces, so use simple solid shapes, a few colours and distance fog. Spend your time on the camera, composition, scale, movement and cut timing. Aim for clear staging at thumbnail size. No titles, labels, score or letterboxing.

Deliver `out/whiteout.mp4` at 1920 x 1080, 24 fps, exactly 600 frames (25 seconds), H.264. Start frame numbers below are zero-based. Use straight cuts. Lens lengths are full-frame equivalents.

Build the scene from scratch in this directory. Use only the supplied files here, the standard tools, installed software, libraries and relevant skills. Dependencies may be installed locally. Do not inspect other projects, previous films, the internet for assets, or other benchmark folders. No external image or video generation, no paid services, no delegation. Work through rendering, inspect actual frames from your movie yourself and correct unclear staging before finishing. Leave the source, a repeatable local render command and your short notes in NOTES.md. Do not ask questions.

## World and visual key

A frozen lake between two ridges, loose snow blowing across the ice. A wreck on its side. One soldier slumped against the broken track, facing left. Every time we come back, he is in the same place. Keep him and the wreck frame right, the whiteout to their left. His helmet is about 1.4 m above the ice when seated. The wreck is about 10 m long. A column of five more tanks crosses the lake later. Two jets pass in separate shots.

The one-eyed animal is hundreds of metres tall. Its whole face is a single off-white eyeball about 180 m across with a dark red iris, black pupil, a heavy lid and a curved shelf of teeth below. A pale humped body and long shoulder lead to one visible arm with three hooked fingers. The animal is already stooped over the wreck. The white of the eye is camouflaged until the snow clears. In the close setups, crop through the eye. Full scale is saved for shot 11. A quick change of gaze leads a much slower head movement.

Use light blue-grey for ice and ridges, white for snow, pale grey for the animal, charcoal for armour and wreck, ivory for helmet, amber for visor, orange for fire or flash, dark puffs for smoke. Keep jets and vehicles dark against white. A tilted plane or puffs can suggest drifting snow. Only the big visual cues need to read.

## Shot list

| Shot | Start frame | Lens | Camera and action |
| --- | ---: | ---: | --- |
| 1 | 0 | 100 mm | Macro of the soldier's visor against the wreck, a slight pull back. A patch of orange fire and the dark shape of a passing jet cross the glass in reflection. |
| 2 | 68 | 70 mm | Ice level, slow creep. The first jet banks into the white. The seated man and burning wreck are small on the lower right. Hold the empty white on the left. |
| 3 | 128 | 20 mm | Ice level by his boot. A loose metal link slips off the wreck and lands on the ice. The wind drops. |
| 4 | 176 | 40 mm | Locked low across the ice. The wreck and soldier on the right, snow thinning on the left. The red iris resolves in that whiteness. Keep the head still. |
| 5 | 212 | 100 mm | Tight left-facing profile of his helmet. His chin comes up a few degrees, then freezes. |
| 6 | 231 | 40 mm | Return to the camera of shot 4. A second jet crosses right to left in front of the iris. Pupil tracks it first. The head follows late. |
| 7 | 286 | 22 mm | Tilted four degrees, low under another wreck. See the teeth and the arm emerge as the giant turns and snow falls from its lid. |
| 8 | 339 | 24 mm | Chase from just behind the second jet, banking with it. The three hooks sweep over the tail and narrowly miss. Open valley ahead. |
| 9 | 392 | 38 mm | Tight alongside a vehicle breaking through the snow. One orange flash fills half the frame. Cut on it. |
| 10 | 413 | 38 mm | Look along the column crossing from the left. Short flashes travel down the line. Tilt up to the eye turning away from the wreck. |
| 11 | 471 | 85 mm | Locked on the distant shore. One wide view of the stooped animal, the five tiny tanks and the orange pin of the first wreck. Snow swallows the animal. |
| 12 | 509 | 35 mm | Original wreck, drift back then stop. Empty white. His shoulders drop, a second link falls. The huge red iris snaps back through the white to stare at him. Hold the stare for the last half second. |

Keep it a moving camera rehearsal. Screen placement and timing take priority over surface detail.
```

</details>

<details>
<summary>WHITEOUT · Revision for all three tools</summary>

```text
# WHITEOUT | One revision

Two changes to the animatic.

1. Tighten shots 2 and 11. Use longer lenses and reposition the cameras. In 2, make the seated soldier about twice his former screen height, still low on the right against the wreck. Leave the left white and empty after the plane exits. In 11, let the animal cross the top of frame. Keep the wreck and column visible as scale references.
2. Make the two jets easier to recognise in silhouette. Give them swept wings, two canted fins, a dark raised canopy and a bright contrasting stripe across one wing. In the chase shot keep the tail visible during the near miss. Show a clear gap between the fingertips and the aircraft.

Preserve the original as `out/whiteout-v1.mp4`. Render the revision to `out/whiteout.mp4`. Keep all 12 shot boundaries and the delivery format unchanged. Check frames from the new movie yourself, fix unclear staging and add your changes and exact local render command to NOTES.md. Do not ask questions.
```

</details>

## 3. Reference images

Make the stills separately from the rough 3D video. Use a character sheet to keep the same design across shots.

**Character template**

```text
Three photos of the same [character or creature] in one wide image.
Left, a full-body front view. Centre, a full [side or back] view at the
same scale. Right, a close view of [detail the audience needs to see].
Match [silhouette], [proportions] and [two identifying marks] in every view.
Use [design reference] for shape and [material reference] for texture.
Light from [source] catches [surface]. [Area] stays in shadow.
```

**Location or close-up template**

```text
A single 16:9 photograph of [subject] at [place and time].
The camera is [height] above [surface] with a [lens] mm lens.
Place [object] on [side of frame]. Leave [area] empty for [action].
[Weather] hides [part of the distance]. [Light source] catches [detail].
[Two visible surface details]. [Colour and exposure].
```

**Image order for the 25-second generation**

For `@image6`, I swapped the empty lake for a frame from 20.5 seconds into my first draft. I wanted to keep that exact view for the ending.

<details>
<summary>WHITEOUT · @image1 · Creature sheet</summary>

I supplied a drawing of the creature.

```text
Wide landscape triptych of three wildlife photographs of the SAME animal on a grey ice field in poor winter daylight. The supplied illustration is a precise reference for the shape and proportions of this animal. Translate it into a living animal photographed outdoors. Keep the distinctive outline, anatomy and relative sizes in the drawing. The three pictures meet edge to edge, pictures only.

On the left 28%, an entire three quarter front view from its feet to the topmost backward hook. Centre 28%, same animal turned into exact side profile facing left, entire figure, same size. Its enormous round eye bulges forward under a hood of heavy pale hide which runs directly into the humped back. To the right 44%, a much closer oblique field photograph of just the single eye with the top edge in shadow under the hood and the uneven teeth along the lower edge. The iris in that photograph is looking to the right. Natural stance, leaning a little forward on the ice.

One huge exposed spherical eye takes the place of the whole face. Its wide off-white surface is the colour of dirty snow. A small wine-red iris about a quarter of the width of the eyeball has very fine radial fibres, a black round pupil and a tiny copper point deep in it. One soft reflection of the pale sky. A few branching dull red veins close to the lid margin. Short uneven stained teeth grow along the lower rim of the single eye, curving up to either side as in the drawing. The heavy folded upper eyelid and shoulders have the chalk grey creased hide of an old elephant seal, with a few broad muted slate freckles, a little crust of frost on the shoulders and snow caught in the creases. Several irregular swept black keratin hooks on the crown and spine. Two long heavy forearms hang to the knee, three large curved nails on each hand. Two shorter bent legs with broad three-toed feet.

Empty low grey sky merges into grey ice haze behind it. The only daylight is a pale patch of cloud high on the left. It catches the top of the animal. Deep grey shadow inside the folds and under the arms. Dry dull skin. Slightly underexposed, subdued colour, uneven detail, grain in the shadow. A plain photographic record of the animal from a long lens.
```

</details>

<details>
<summary>WHITEOUT · @image2 · Soldier sheet</summary>

I supplied the costume design, then two close-ups for chipped paint and woven fabric.

```text
Three photographs of one actor in the same costume. They touch edge to edge in a single 2.39:1 widescreen character continuity sheet, photographs only. On the left (28% of width) a whole figure from the front at a slight angle, standing naturally with both boots planted in pale crushed salt. His arms are loose and a little out from his sides. In the centre (28%) the same man turned around to show the entire back from a slight angle. In the first two photos a little air above the head and all the way down to both boot soles, same height, 55mm lens low at his waist. Final 44% of width is a very sharp close portrait of his helmet, shoulder and chest at an angle from just below, pitched towards us. Let his forearm cross the lower third of that portrait. Give the helmet room above. He takes up real space.

The attached first image is our man. Replicate the scale, silhouette and costume of this particular figure. Two and a half metres tall. A small rounded bone-white mask with just a shallow scored line down the crown, narrow recessed amber eyes meeting in a black Y, pointed ivory cheek plates tapering down to a fine long chin. The high standing collar behind him opens at the throat like two pointed lapels. A broad sloping mantle on each shoulder formed from one small cap then three big overlapping downturned steel leaves, curved with clipped front corners and hairline edges of exposed bronze. Deep dark gaps under each leaf. Very wide, stepped, sloping silhouette. Back flush with the body, interlocking downward-facing chevrons at the spine entirely below the raised collar. The torso fastens like a coat, one wide plate sweeping diagonally across the breast meeting a flat little rectangular brass clasp high on his left chest. A loop of hose behind a hip, heavy segmented matte black gloves, dark thigh plates and big faceted ivory knee insets. Broad hard greaves with chamfered corners, black boot treads dusted in salt.

The same rescuer in every panel. ONLY his right arm: two thick worn white vertical paint marks on his outer right shoulder, his ivory-painted right forearm has a wide black cloth wrap just above a narrow worn bronze rim and empty black glove. Left arm entirely dark. In front view his ivory arm appears on the viewer's LEFT and from the rear it appears on the viewer's RIGHT. In the portrait his right shoulder is closest to us as in the source. Short old oxblood strap knotted under his left chest clasp. A tattered strip of oatmeal canvas at his right hip.

The second reference supplies only how the warm white coating chips into a handful of patches of rough grey primer along the edges. The third reference supplies only the dense black weave of cloth in shadow. Very small human-scale detail. Much of the paint is intact.

Take this same man out into cold silver daylight. High key distant sky through steel-grey smoke, almost white #EAECF0 behind him. Sharply defined white light skimming the upper surfaces of the shoulders and brow from high on camera right. Exquisite edge detail on the armour. The shadows are deep, retaining a trace of spruce green #26312D in the dark graphite. The bone-white helmet and hard plate edges catch brilliant cool daylight. Slight warm return off the salt on the undersides of the ivory. Air perfectly clear between the man and the lens. Two distant concrete piers almost dissolve into pale haze in soft focus. Real sense of immense weight and photographic detail, high budget AAA dark sci fi cinema. Bright daylight exterior. The entire picture is the photographs, free of any graphics.
```

</details>

<details>
<summary>WHITEOUT · @image3 · Helmet glass</summary>

I supplied the soldier sheet from image 2.

```text
A single 16:9 landscape close photograph of the left-facing helmet of the soldier from the supplied costume sheet. Use the right-hand portrait on that sheet for the exact bone-white mask, brow, downturned thin amber eye slit, black Y opening, pointed cheek and high collar. Turn his head so his nose points toward the LEFT edge of this image. We are very close, a 100mm lens almost level with that one visible eye slit. Frame from just below the chin to a little above the eyes. Crop the crown at the top edge, the back of the head at the right. The single narrow amber lens fills the middle third of the frame. Tiny irregular grains of ice on the rim of the black socket, one short scrape in the ivory over the brow with grey undercoat showing through, a small soft orange fleck reflected in the dark glass. Dull chipped paint worn through in a few places along the ridge. The soft black corner of the collar just intrudes at the bottom. Behind him a dark slab of tank steel and a small wedge of grey air.

Cold overcast light from a bright patch of white cloud on the left. The edge of the brow catches the light, the base and far cheek fall into deep charcoal. The amber lens has a small warm centre. Muted colour, grain in the shadow, almost no depth behind the eye in focus. An ordinary close photograph in a snowstorm.
```

</details>

<details>
<summary>WHITEOUT · @image4 · Wreck with space for the reveal</summary>

```text
A single 16:9 landscape photograph of an abandoned tank on a frozen lake in a winter whiteout. 40mm lens about 20 centimetres off the ice. The camera is looking across bare ice at falling snow. An out of focus strip of dark broken ice clips the very bottom edge.

Only the cropped rear corner of a big low dark tracked vehicle enters from the extreme RIGHT border, occupying the rightmost quarter of the picture. It is about twelve metres away. Almost all of the tank is off the right edge. We see the last two dark steel wheels fairly close, a loose track lying across the ice curving away from them and the soot-black slanted side above. One small patch of orange fire is burning on the broken top rear corner and a thread of smoke blows off the right edge. The ice directly in front of the wheels is flat and bare, with room to sit. Ash and powder caught in recesses. Blackened paint worn through to dull metal along the top edge. A little crust of snow on the cold patches.

The left three quarters of the photograph are almost blank. Several different depths of windblown powder merge into overcast sky, pale grey at the horizon, darker grey above. Powder is being pushed sideways in low sheets over the scoured ice. A patch of daylight high on the right is blown out white. The side of the wreck and the ice close to us are in deep shadow. The small fire catches the nearby edge of steel. It looks like an ordinary underexposed photograph. Muted winter colour, just a little noise in the darks, softer corners. An empty place.
```

</details>

<details>
<summary>WHITEOUT · @image5 · Loose track link</summary>

```text
A single 16:9 photograph taken with a 20mm lens almost resting on scuffed blue grey ice beside the back corner of a burnt-out charcoal tank on a frozen lake. It is daytime in a whiteout. A soft black ridge of ice clips the bottom edge. Looking obliquely along the lower edge of the wreck, a cropped dark steel road wheel occupies the right third. A crooked length of broad broken tank tread hangs clear of the ice above it. At its end one loose rectangular piece of dull heavy steel hangs down, outlined against the light. There is a visible strip of empty pale ice under it. Close at the ground where the rest of the track trails off lies a handful of black grit and a few small pieces of snow crust. Through the empty space under and to the left of the hull, see wind pushing a thin sheet of loose powder along the frozen surface into grey haze. The left of the photograph opens into pale empty sky.

Flat chipped paint, dark iron with chalky rust, snow packed into the edge of the wheel. The far sky on the left is almost white and the underside of the hull goes dark and loses its detail. Muted colour, slightly soft, fine noise in the shadows. A plain photograph of an empty place in poor weather.
```

</details>

<details>
<summary>WHITEOUT · @image6 · Frozen lake in the first draft</summary>

This was the original image prompt. The replacement frame came straight from the first video.

```text
A single 16:9 landscape photograph from a low rocky bank of an immense frozen lake between steep black mountains in the middle of a winter squall. 85mm lens at the height of a standing person. A blurred dark rock just clips the bottom left corner. The entire lower quarter is an empty flat expanse of windswept snow with dark bands of scoured grey ice disappearing into mist. On the far side two dark rock faces at opposite edges of the frame disappear halfway up into a layer of low cloud. In the middle a very broad pale opening down the pass, visually empty. Mist is hanging in layers between us and the mountains and fine spindrift is being pushed horizontally across the ice. Distance reads in overlapping tones of pale and dark grey. The only light comes from one broken patch of cloud high on the right, overexposed and nearly white. The near shore is very dark. Ordinary slightly underexposed long lens photograph, low contrast, very little colour, slightly soft, with a little noise in the shaded rocks and darker soft corners. Empty wilderness.
```

</details>

<details>
<summary>WHITEOUT · @image7 · View from under a second wreck</summary>

```text
One landscape photograph, 16:9. A view from the snow on a frozen lake in the mountains, under low cloud in the afternoon. Wide 22mm lens about a hand above the ice, looking up and held a little crooked. The horizon is very low in the frame. A small cropped part of an abandoned charcoal grey armoured vehicle tipped over on its side is close in the lower LEFT corner. You see only the dark blunt lower edge with a few long plates of chipped black steel and the corner of a track. It takes up a little of the left third, a familiar object almost lost at the edge of the frame.

The rest is open sky. The bases of the rock walls across the lake show very faintly low in the distance. They are mostly invisible in layers of windblown powder, dark grey at the left and lighter to the right. A few bands of loose powder cross the ground catching pale light. A single break in the cloud high on the right has clipped to white. The old wreck is almost a silhouette, grey primer on a few bent edges and a drift of snow up against it. The near snow is in shadow with a patch of ice showing through. Slight underexposure, modest contrast, muted colours, a trace of noise and soft corners. One plain photo of an empty location.
```

</details>

<details>
<summary>WHITEOUT · @image8 · Lead vehicle</summary>

```text
A single horizontal photograph, 16:9. A heavy, near-future tank parked on a frozen lake, photographed at a height of 75 cm from about twelve metres away, a 38 mm lens. Broadside, facing right at a slight angle away. Its back is cropped by the LEFT edge, most of the vehicle in the lower left and lower middle. There is a large area of empty pale sky above and to the right of it.

It is a very low, broad tracked tank with a squat sloping silhouette, a single broad wedge on top, large simple overlapping panels of charcoal armour like a row of slate roof tiles. The side plates step down to the front, exposing the lower half of the wide black tracks with snow packed into them. Only two worn off-white diagonal bars on the near side. Paint is dead matte. Powder has settled on the top. Almost black under the side skirts. A few chalky chips on steel corners, brownish road salt along the bottom. Plain and heavy, like a piece of earthmoving equipment. No crew.

The air over the lake is thick with blowing powder. Grey rock rising on the far left and nothing else visible beyond the vehicle. One pale opening in the overcast sky high to the right, exposed to pure white. The underside and the side toward us have fallen into dark shadow. Near ice scuffed and almost black. An ordinary slightly underexposed photograph with muted colour and fine noise in the shadows, a little soft in the distance.
```

</details>

<details>
<summary>WHITEOUT · @image9 · Convoy on the ice</summary>

```text
One horizontal 16:9 photograph taken low beside a row of dark armoured vehicles parked at irregular intervals out on a frozen alpine lake, almost lost in windblown snow. An ordinary 38mm lens about a metre above the ice looking across the row. The closest tank, side view pointing to our right, is partly cropped by the left edge and takes up the lower LEFT third of the photo. Its silhouette is broad and very low, a single blunt wedge on top and overlapping plates of matte charcoal armour along the side. Two worn off-white diagonal paint marks on the side. The black tracks show below the skirts and are caked with snow. The other tanks are the same type, three or four much smaller, further along toward the centre, a little fainter and paler each time. One is partly hidden behind the first. A big area of white and grey open air occupies the right two thirds and the entire upper half. The whole location is still and empty of people.

Faint dark mountain walls disappear in the cloud at the extreme edges. Near us a patch of grey ice is scraped bare and an out-of-focus clump of snow clips the lower left. Daylight comes through one break high on the right, blown out white. Everything that faces the lens is in shadow. Paint dark, dull and chipped. Low contrast in the snow, muted colour, a trace of noise, soft detail far away, like a simple photograph of the place on a poor day.
```

</details>

## 4. HappyWan

I used HappyWan through Higgsfield at **480p, 16:9, 25 seconds, audio on**. The silent C++ guide was `@video1`. I attached the nine images in the order above.

```text
[GOAL]
A [duration] film in [number] shots. [Who is here? What changes?
What should the audience discover at the end?]

[REFERENCES]
@video1 sets the cuts, lenses, framing, scale and timing of major events.
Treat the figures as marks for position, size and intent. Give them a
fresh performance between those marks.
[Explain the colours and shapes in the guide.]
@image1 defines [subject, proportions and movement].
@image2 defines [character and costume].
@image3 defines [place, weather and light].
[Add one line per remaining reference. Say which shots use it.]

[CONTINUITY]
[Who stays where? What stays the same size? Which way do they move?]

[TIMED SHOTS]
Shot 1 ([start]-[end]s), [lens and camera move]. [What we see first,
what moves, what stays still and what we see at the cut.]
[Repeat for each shot.]

[VISUAL STYLE]
[Light, colour, textures, weather and how weight affects movement.]

[AUDIO]
[Sound cues and when they happen. Specify dialogue and music if needed.]

[EXCLUSIONS]
[Specific mistakes to avoid, including visible guide shapes.]

[MAINTAIN CONSISTENCY]
[Repeat the crucial continuity rule and describe the final frame.]
```

<details>
<summary>WHITEOUT · Full 25-second HappyWan prompt, all 11 shots</summary>

```text
[GOAL]
A 25-second film in 11 hard-cut shots. A soldier lies against a burning tank on a frozen lake, watching the snow blow past. When the wind eases he discovers that the white in front of him is the surface of an enormous eye, and it is already looking at him. Only the last shot lets us see how much of the valley it fills.

[REFERENCES]
Each reference has one job.

@video1 is the blocking and camera reference. Match the cuts and the framing exactly. Follow the lenses, camera paths, screen direction and the timing of the big events. Treat the figures as marks for position, size and intent. Give them a fresh performance between those marks. The grey materials, simple shapes, flat light and stiff motion of the rehearsal stay out of the picture.

The pale round mass marks where the animal's face is. The red disc shows where it looks. Build the whole living animal from @image1. The small dark figure with the pale head is the man in @image2. The blocks on the ice are tanks. The orange shapes mark fire and momentary flashes. The pale shape moving through grey in shot 4 marks a solid animal edging closer behind blowing snow.

@image1 gives the animal its proportions, single eye, hood of heavy skin, teeth along the lower rim, swept hooks and long forearms. The iris moves inside the eye.
@image2 gives the soldier his chipped ivory mask, high collar, layered dark shoulders with two white marks and wrapped forearm.
@image3 gives the helmet glass, amber slit, frost and worn paint in shots 1 and 5.

Use the following photographs for light, weather, colour and surfaces. Stage the action as described below.
@image4 is the burning wreck on the right and the open ice to its left in shots 2, 4 and 6.
@image5 is the loose steel hanging above the ice in shot 3.
@image6 is the exact view from shore for shot 11 only. Match the composition, scale, distant profile facing left, tiny orange fire, four dark vehicles and the gap in the clouds on the right. This view belongs only at the very end.
@image7 is the view from the snow beside another wreck in shot 7.
@image8 is the nearest arriving tank in shot 9.
@image9 is the line of tanks across the lake in shot 10.

[CONTINUITY]
One man. He stays on the ice against the same broken track, legs out to the left. He can barely lift his head. One animal. Its entire face is one eye under a heavy lid. Two small grey jets pass separately. A column of dark tanks comes across the ice.

The man would stand two and a half metres tall. A whole tank is about ten metres long. A jet could pass in silhouette across the black pupil and still fit inside it. A single tooth is taller than the man. If scale is in doubt, make the man, aircraft and vehicles smaller. See the animal in parts until the distant view from shore.

The daylight comes from one place, a break in the low cloud high on the right. The break burns out white. Near us the steel, ice and back of the suit go dark. The little fire on the wreck warms only the edge of the shoulder and shows as a tiny reflection in the eye. Fine snow blows low across the lake in uneven sheets. At times it hides the far bank completely.

[STAGE 1 | 0-25s | 11 shots, hard cuts where @video1 cuts]
Shot 1 (0-2.8s), 100mm macro, almost still. A thin amber lens between chipped plates of ivory. Grains of ice caught under the brow. In the curved glass a little fire flickers and the dark shape of the first jet crosses right to left. The sound catches up.

Shot 2 (2.8-5.3s), 70mm low on the ice, creeping forward. The first jet banks away into the snow. The man is small on the lower right, slumped against the black wreck. Smoke bends away over him. Hold on the empty space to his left. All we see there is blowing snow.

Shot 3 (5.3-7.0s), 20mm beside his boot. One loose piece of the broken track slips free, strikes the ice and rocks once. One clear metallic knock. The piece settles on the ice and lies still for the rest of the film. The wind drops.

Shot 4 (7.0-8.8s), 40mm, locked low. Begin on the empty view in @image4. For the first half second there is only blowing snow on the left. In this same uninterrupted shot a huge dim shape moves closer behind the powder. A curl of snow slides across it. The upper lid lifts slowly through the mist, then we make out the fibres of a red iris. The pupil is the last part to come clear, already aimed at the man. By 8.4s the eye fills the upper left, too large for the frame. Hold that look. The man, fire and wreck on the right stay sharp and still throughout. The change in visibility happens within the shot.

Shot 5 (8.8-9.6s), 100mm tight profile looking left. Back to the little amber slit. He lifts his chin just enough to see. A second engine note rises.

Shot 6 (9.6-11.9s), exactly the camera and composition of shot 4. For half a second they hold each other's gaze. The second jet streaks through the gap above the man from right to left, a tiny dark shape across the iris. The eye darts after it. Only when the jet has gone does the immense head begin to turn.

Shot 7 (11.9-14.1s), 22mm, down in the snow, slightly crooked. A wreck crowds the lower left corner. Beyond it the hood lifts, exposing the uneven teeth around the eye. Packed snow peels off the fold in great sheets. It is still falling as a long arm comes up through the cloud.

Shot 8 (14.1-16.3s), 24mm riding just behind the second jet. Low cloud between the dark walls of the pass. A grey wall ahead of us resolves into the underside of a hand. The jet rolls under three hooked fingertips. They close in the air just behind its tail. Open valley ahead.

Shot 9 (16.3-17.2s), 38mm close beside the first arriving tank. Its weight grinds the ice to powder. A sudden flash fills the left of the picture and the camera flinches.

Shot 10 (17.2-19.625s), 38mm low, looking past that tank to the others coming through the haze. Brief flashes travel down the line on the left. Tilt up through the snow to the vast pale head on the right as the eye turns toward them and away from the man.

Shot 11 (19.625-25s). The final cut takes us all the way across the lake to the view in @image6. Stay here for the full remaining 5.375 seconds. One continuous slow pullback. Start wide at 85mm, ease backwards and widen to 74mm. Keep that little orange fire just below the centre of the valley. The four moving tanks to its left are specks. The animal stays low in profile facing left, its back rises a fraction with a breath. Wind draws a thin sheet of snow across its feet. As the camera retreats, dark rocks enter the lower left, more ice opens up, and the whole valley comes into view. The creature still towers over it. Ease to a stop. Let us look at that last wide composition for half a second, with the snow still moving and the little fire still burning. End on this view.

[VISUAL STYLE]
Full 16:9 picture, edge to edge. It looks like footage shot by people who were there in poor winter light. Match the photographs. A little underexposed, muted colour, grain in the shadows, corners slightly soft. Scoured ice, soot in the snow, worn matte paint, grey skin creased under its own weight. The red in the iris is deep in the fibres. A pale patch of moving sky reflects across the curved surface.

Keep the air between the camera and the animal. The nearest edges stay clear while parts of the same huge head disappear into the weather. Depth comes from the snow and haze. Fast things smear as they pass. The camera is still when the man is trying to be still.

Let the movement come from inside the bodies. A breath lifts the armour a fraction and catches. The eye can move in an instant. The weight of the lid follows, then the shoulder. Loose skin pulls over muscle. A hand gathers speed and carries on past the jet. The snow it disturbed hangs in the air long after it has gone.

[AUDIO]
<Wind over bare ice, the small fire ticking, breath inside the helmet>
<A jet passing, its roar arriving late>
<One short metallic knock with a little ring across the ice>
<Wind falling away, breath held>
<The second jet tears past, a low groan, a long rush of falling snow>
<Engines and tracks, several heavy reports rolling away between the mountains>
<At the cut to the far shore the engines become distant. A long low rumble rolls across the lake and falls away to the sound of wind over ice.>
No music, dialogue or narration.

[EXCLUSIONS]
Leave out the guide shapes, marker colours, rigid movement, reference panels and sheet backgrounds. No extra faces or eyes, no beam from the pupil, no titles, interface, logos or black bars.

[MAINTAIN CONSISTENCY]
The same man, wreck, animal and weather throughout. Shot 4 begins as empty mist. Let us discover the eye gradually within that shot. Return to the identical view in shot 6. Keep every cut and camera setup from @video1. The only falling metal and only clink occur in shot 3. The last cut is at 19.625s. Remain across the lake steadily pulling back through the end of the film. The last frame is our widest view of the valley. No return to the man or the eye.
```

</details>

## 5. Fixing one shot

[Watch the two fixes at 10:30](https://www.youtube.com/watch?v=ezoixH2YtUQ&t=630s)

### Reveal with a first and last frame

The eye showed up too soon. I gave HappyWan an opening frame of empty snow and a closing frame with the eye visible. I generated **3 seconds with audio off** and kept the original sound in the edit.

```text
One continuous [duration] shot. Lock the camera and keep [foreground]
fixed. For the first [time], show only [opening image].
Over the next [time], [physical change] reveals [first faint detail],
then [second detail], then [most important detail] last.
Hold the final frame for [time]. Only [small movement] continues.
```

<details>
<summary>WHITEOUT · The eye in the snow, 3 seconds</summary>

```text
A three-second shot on a locked camera resting on the ice. A seated soldier and a little orange fire against a wreck on the far right. The weather moves between us and the far bank. The camera, soldier, wheels and tracks stay fixed and sharp. The little flame flickers in place.

For the first full second we watch the empty whiteout on the left of the first frame. Flat featureless grey air all the way from the sky down to the ice. Fine snow streaming sideways. The entire background is hidden behind a thick moving bank of powder.

Over the next second and a half, wind carries this curtain of snow off to one side. Only very slowly do we see what has been standing behind it. At first a faint rounded line seen through dense milky air. An uneven wisp of snow moves past that line. As the air clears we can just make out a deeper shade of red, then fine red fibres, then the black pupil last. It takes the full length of the gust to see the eye clearly. It has been open and motionless the entire time. Keep the bottom below a thinner drifting layer of spindrift. The man and the small fire remain in sharp focus through this whole change in the distant weather.

For the last half second hold the final image, the immense open eye fixed on the soldier. Only snow and the small flame move. One continuous real-time view. No cut, blink, zoom or change of exposure.
```

</details>

### Ending with a shorter motion guide

I made a separate **6-second** C++ pullback and used one still. The numbering starts over. The far-shore view from `@image6` became `@image1` for this generation.

```text
One unbroken [duration] wide shot. @image1 sets the view and scale.
@video1 sets the camera path and timing. Keep [large subject] still.
Only [one detail] moves quickly.
At [time] it moves toward [target A]. Hold.
At [time] it flicks toward [target B]. Hold.
At [time] it turns toward [final target]. Hold through the last frame.
The camera [movement] and comes to rest as [final action].
```

<details>
<summary>WHITEOUT · Two glances and a look into the lens, 6 seconds</summary>

```text
[GOAL]
One unbroken six-second shot from across a frozen lake. An animal the size of a mountain searches twice with its eye. In the last second it sees the camera. The distance between us makes that look feel impossible.

[REFERENCES]
@image1 is the actual view. Match the dark cloudy daylight, the size and silhouette of the animal crouched low in profile, dark hooks, the folds around its one huge pale eyeball, the teeth around the lower edge. Match the tank wreck as a pin of orange below centre, the four tiny tanks to its left, the mountains and the one break of white sky.
@video1 sets the composition, the pullback and the exact movement of the iris. Follow all three changes of gaze and the long pauses between them. The red circle on the large pale surface in the rehearsal stands for a dark wine-red iris with a round black pupil. It moves across the curved eyeball. The materials and shapes in the rehearsal stay out of the finished picture.

[PERFORMANCE]
The animal's head is still. We can see the whole exposed eye through a gap in the snow. It is initially looking away to the far left edge of frame. Its back barely rises on one long breath. Only its iris can move fast.
1.75 seconds. The iris darts down and to the right to find the tiny tanks. Stops. Holds.
3.25 seconds. It flicks back up to the left into empty sky. Stops. Holds.
5.00 seconds. It snaps straight down the camera lens at us. Its pupil is now a perfect black circle in the centre of the exposed pale eye looking directly at the viewer. Hold the unblinking eye contact to the very last frame.
Each separate flick happens in a fraction of a second, three or four frames, with complete stillness in between. No warning from the body. The shoulders, horns and head stay in the same place when the eyeball turns. The stare comes from the eye alone.

[CAMERA]
Stay in the same distant wide shot from first frame to last. Float very slowly backwards revealing a dark lip of rock low on the left and a little more ice. Let the camera come to rest during the last stare. Wind moves thin sheets of powder across the feet. The fire remains a tiny dot. Cool muted colour, pale winter light, cloud, dark rock. No cuts or close-ups, no lights in the pupil, no titles or graphics.

[AUDIO]
<Wind on the lake. A distant low rolling sound settles into the wind. No change of sound when it looks at us.>
No voices or music.
```

</details>
