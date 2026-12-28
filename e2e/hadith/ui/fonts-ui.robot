*** Settings ***
Documentation       UI: every bundled font draws the books' text whole and on its line, as the reader sees it in the real
...                 window. WebKit draws a word moved by its last character's vertical offset: without the joiner of
...                 app/ui/src/text.ts, اللهُ was drawn 9-10 px off its line in the reader (Amiri), and لَا above its
...                 neighbours (Scheherazade New). The words are found where they are drawn
...                 (resources/Baseline.py): on one line, their drawn baselines agree. The fonts are those the settings
...                 offer, each with a glyph for every character of the data; a font taken out of them becomes the first,
...                 Noto Naskh. Where its marks stand is seen on a picture of each font, looked at when it was taken.
Library             ../../resources/Baseline.py
Library             ../../resources/libraries/Visual.py
Resource            ../../resources/ui.resource
Suite Setup         Open The App On    /node/5
Suite Teardown      Close The App
Test Tags           ui    hadith    fonts


*** Variables ***
${TOLERANCE}    2
@{FONTS}        Noto Naskh    Amiri    Kitab    Nazli
@{REMOVED}      Scheherazade New    Lateef    Harmattan    KacstNaskh    Parastoo
# البخاري 2433: «لَا يُعْضَدُ عِضَاهُهَا»، «وَلَا تَحِلُّ لُقَطَتُهَا إِلَّا لِمُنْشِدٍ»
${LAM_ALEF}     /node/3939
${PICTURES}     ${CURDIR}/../../resources/files-to-compare/visual
# marks over tall letters and low ones, two on one letter, the hamza below after a lam, words the user looked at
@{MARKED}
...             لَ كَ دْ رِّ هُ خِ بِ جّ طً ثٌ
...             الْإِمَامُ لِإِيمَانِهِ يَتَثَبَّتُ
...             إِنَّمَا الْأَعْمَالُ بِالنِّيَّاتِ
...             لِكُلِّ امْرِئٍ ﷺ (١٢٣)
...             النّبِيِّ لِأَنَّ أَلْفٍ لَا


*** Test Cases ***
Noto Naskh: A Hadith Is Drawn On One Baseline, Line By Line
    [Template]    The Reader Is Drawn On One Baseline In
    Noto Naskh

Amiri: A Hadith Is Drawn On One Baseline, Line By Line
    [Template]    The Reader Is Drawn On One Baseline In
    Amiri

Kitab: A Hadith Is Drawn On One Baseline, Line By Line
    [Template]    The Reader Is Drawn On One Baseline In
    Kitab

Nazli: A Hadith Is Drawn On One Baseline, Line By Line
    [Template]    The Reader Is Drawn On One Baseline In
    Nazli

Noto Naskh Is The Font Of A New Reader
    [Documentation]    The first of the settings' fonts, and the one a first start draws with.
    Forget The Preferences And Start Again
    The Font In Use Should Be    Noto Naskh

The Default Of An Older Version Becomes The Default, A Choice Stays
    [Documentation]    0.7.8 kept «Amiri» with every other preference, chosen or not: it becomes the default of now. The
    ...    same font chosen in the settings since then is kept from one start to the next.
    Keep The Preferences And Start Again    {"theme": "auto", "textSize": 28, "textFont": "Amiri", "nav": "auto"}
    The Font In Use Should Be    Noto Naskh
    Press    settings-font-Amiri
    Reload The Page
    The Font In Use Should Be    Amiri
    [Teardown]    Forget The Preferences And Start Again

Every Font Draws The Marks Where They Belong
    [Documentation]    WebKitGTK draws a mark that a font only moves up or down off its letter: Noto Naskh Arabic as
    ...    published had its dots and harakat on the letters. The hamza of «الْإِمَامُ» is under its alef, not between the
    ...    letters; in Nazli as published the fatha of «أَ» lay in its hamza, and a
    ...    shadda alone took the haraka of the next letter («جّ طً»). Regular and bold, each against its picture
    ...    (VISUAL_UPDATE=1 takes it anew).
    [Template]    The Marks Look Like Their Picture In
    FOR    ${font}    IN    @{FONTS}
        ${font}
    END

Every Font Sets The Dot Of A Grade In The Middle Of The Name
    [Documentation]    A font that tells no height of its small letters had the dot above the name (Noto Naskh as
    ...    published). The middle of the dot is where it is in Amiri, measured from the line, to a pixel and a half.
    VAR    &{places}=    &{EMPTY}
    FOR    ${font}    IN    @{FONTS}
        Use Font    ${font}
        ${places}[${font}]=    Height Of The Middle Of A Line
    END
    FOR    ${font}    IN    @{FONTS}
        Should Be True    abs($places[$font] - $places["Amiri"]) <= 1.5    ${font}: ${places}
    END

Every Font Offered Draws لَا On The Line Of The Words Beside It
    [Documentation]    البخاري 2433, whose لَا، وَلَا and إِلَّا the user saw above the other words, in each font the
    ...    settings offer.
    ${offered}=    The Fonts Offered
    FOR    ${font}    IN    @{offered}
        The Text Is Drawn On One Baseline In    ${font}    ${LAM_ALEF}    lam
    END

Every Font Offered Has Every Character Of The Data
    [Documentation]    Regular and bold: a letter or a mark in the font itself, any other sign in it or in Amiri, the
    ...    next of the list (style.css); none left to the system's fonts.
    ${offered}=    The Fonts Offered
    ${chars}=    Characters Of The Data
    ${letters}=    Evaluate    [c for c in $chars if __import__("unicodedata").category(c) in ("Lo", "Mn") and c != "ﷺ"]
    # ٰ and ٱ are the app's own words' (Baseline.py), not in the data
    ${letters}=    Evaluate    [c for c in $letters if c not in "ٰٱ"]
    FOR    ${font}    IN    @{offered}
        ${others}=    Evaluate    [f for f in $offered if f not in ($font, "Amiri")]
        FOR    ${weight}    IN    400    700
            ${none}=    Characters Without A Glyph    ${{ [$font] }}    ${{ $others or ["Amiri"] }}    ${letters}    ${weight}
            Should Be Empty    ${none}    ${font} ${weight} lacks ${none}
            ${none}=    Characters Without A Glyph    ${{ [$font, "Amiri"] }}    ${others}    ${chars}    ${weight}
            Should Be Empty    ${none}    ${font} ${weight}, then Amiri: none has ${none}
        END
    END

A Font No Longer Offered Is The First Of The List
    [Documentation]    Kept in the preferences by an older version, it becomes Noto Naskh: in the reader and in the settings.
    FOR    ${font}    IN    @{REMOVED}
        Keep The Font And Start Again    ${font}
        Show    /node/5
        Wait For    viewer-content
        ${family}=    Font List Of    .text.reading
        Should Be Equal    ${family}    Noto Naskh, Amiri    ${font}
        Show    /settings
        Wait For    settings-font-Noto-Naskh
        Element Attribute Value Should Be    css:[data-robotframework-id="settings-font-Noto-Naskh"]    aria-checked    true
        ${removed}=    Evaluate    $font.replace(" ", "-")
        Page Should Not Contain Element    css:[data-robotframework-id="settings-font-${removed}"]
        ${family}=    Font List Of    [data-robotframework-id="settings-sample"]
        Should Be Equal    ${family}    Noto Naskh, Amiri    ${font}
    END

Every Font Draws A Word Ending In A Haraka Whole With Its Joiner
    FOR    ${font}    IN    @{FONTS}
        Use Font    ${font}
        ${widths}=    Widths With And Without Joiner    أصلٌ    مَعْرُوفٌ    اللَّهُ    الكِتابُ
        FOR    ${w}    IN    @{widths}
            Should Be True    abs(${w}[joined] - ${w}[plain]) < 0.5    ${font}: ${w}[word]
        END
    END

The Reader's Text Is In The Chosen Font, Then Bundled Fonts Only
    FOR    ${font}    IN    @{FONTS}
        Use Font    ${font}
        Show    /node/5
        Wait For    viewer-content
        ${family}=    Font List Of    .text.reading
        Should Be Equal    ${family}    ${font}, Amiri
    END

The Text On Screen Carries The Joiner After A Word-Final Mark
    Use Font    Amiri
    Show    /node/5
    Wait For    viewer-content
    ${text}=    Execute Javascript    return document.querySelector('.text.reading').textContent
    Should Contain    ${text}    اللهُ\u200c
    Should Not Contain    ${text}    \u200f

The Font Chosen In The Settings Draws The Sample
    Show    /settings
    Press    settings-font-Kitab
    ${family}=    Font List Of    [data-robotframework-id="settings-sample"]
    Should Start With    ${family}    Kitab,
    Press    settings-font-Noto-Naskh


*** Keywords ***
The Fonts Offered
    [Documentation]    The fonts of the settings' choice, two or more.
    Show    /settings
    Wait For    settings-font-Amiri
    ${offered}=    Fonts Offered
    Should Be True    len($offered) >= 2    ${offered}
    RETURN    ${offered}

Keep The Font And Start Again
    [Documentation]    The font written in the preferences as an older version kept it, and the page loaded again.
    [Arguments]    ${font: str}
    Keep The Preferences And Start Again    {"textFont": "${font}"}

Keep The Preferences And Start Again
    [Documentation]    The preferences as an older version kept them, and the page loaded again.
    [Arguments]    ${prefs: str}
    Execute Javascript    localStorage.setItem("talib.prefs", JSON.stringify(${prefs}));
    Reload The Page

Forget The Preferences And Start Again
    [Documentation]    The page as a new reader sees it first.
    Execute Javascript    localStorage.removeItem("talib.prefs");
    Reload The Page

Reload The Page
    [Documentation]    The page loaded again, as at the next start.
    Execute Javascript    location.reload();
    Wait Until Keyword Succeeds    20s    200 ms    Page Is Reloaded With Latin Digits

The Font In Use Should Be
    [Documentation]    In the settings' choice, their sample and the reader.
    [Arguments]    ${font: str}
    Show    /node/5
    Wait For    viewer-content
    ${family}=    Font List Of    .text.reading
    Should Be Equal    ${family}    ${font}, Amiri
    Show    /settings
    ${id}=    Evaluate    $font.replace(" ", "-")
    Wait For    settings-font-${id}
    Element Attribute Value Should Be    css:[data-robotframework-id="settings-font-${id}"]    aria-checked    true

The Marks Look Like Their Picture In
    [Documentation]    The marked words in the font, regular and bold, against the picture kept of them.
    [Arguments]    ${font: str}
    ${name}=    Evaluate    "marks-" + $font.lower().replace(" ", "-")
    ${shot}=    Marked Words Drawn In    ${font}    ${name}
    Check Against Baseline    ${shot}    ${PICTURES}    ${name}    ssim=0.97

Height Of The Middle Of A Line
    [Documentation]    How high above the line a dot set in its middle stands, at 32 px.
    ${height}=    Execute Javascript
    ...    const line = document.createElement("div"); line.style.cssText = "font:32px/2 var(--text-font);direction:rtl";
    ...    line.innerHTML = 'عقبة<span style="display:inline-block;width:12px;height:12px;vertical-align:middle"></span><span style="display:inline-block;width:1px;height:0"></span>';
    ...    document.body.append(line); const [dot, foot] = [...line.children].map((e) => e.getBoundingClientRect());
    ...    line.remove(); return foot.bottom - (dot.top + dot.bottom) / 2;
    RETURN    ${height}

Marked Words Drawn In
    [Documentation]    The words over the page, black on white, large, in the font list of the books' text: their picture.
    [Arguments]    ${font: str}    ${name: str}
    Use Font    ${font}
    Execute Javascript
    ...    document.getElementById("marked")?.remove(); const box = document.createElement("div"); box.id = "marked";
    ...    box.style.cssText = "position:fixed;top:0;left:0;width:620px;z-index:9999;padding:8px;background:#fff;color:#000;direction:rtl;white-space:nowrap;overflow:hidden;font-family:var(--text-font);font-size:40px;line-height:1.8";
    ...    for (const w of [400, 700]) for (const t of ${{ __import__("json").dumps($MARKED) }}) {
    ...    const line = document.createElement("div"); line.style.fontWeight = w; line.textContent = t; box.append(line); }
    ...    document.body.append(box);
    Wait Until The Fonts Are Loaded
    Wait Until The Screen Is Still
    ${shot}=    Capture Element Screenshot    id:marked    ${name}.png
    Execute Javascript    document.getElementById("marked").remove();
    RETURN    ${shot}

The Reader Is Drawn On One Baseline In
    [Documentation]    Bukhari 1 in the reader, in the font; among its words, اللهِ or اللهُ (a haraka at the end, which
    ...    drew off the line before the joiner).
    [Arguments]    ${font: str}
    The Text Is Drawn On One Baseline In    ${font}    /node/5    haraka

The Text Is Drawn On One Baseline In
    [Documentation]    A hadith in the reader, in the font: on each line with two words measured or more, their drawn
    ...    baselines within the tolerance (2 px), the words of the kind asked for among them. The text is drawn plain
    ...    black for the measure (the reader colours narrators and words of transmission, which the ink probe would not
    ...    see).
    [Arguments]    ${font: str}    ${hash: str}    ${among: str}
    Set Window Size    1280    1400
    Use Font    ${font}
    Show    ${hash}
    Wait For    viewer-content
    Use Plain Ink
    Wait Until The Fonts Are Loaded
    # measured again while the text still settles (the window just resized, the font's first load): a word taken on
    # the line below gave a line's height (21 px); a baseline really off stays off and fails all the same
    Wait Until Keyword Succeeds    5x    1s    The Words Measured Agree On Their Baseline    ${font}    ${among}

The Words Measured Agree On Their Baseline
    [Documentation]    One measure of the reader's text: its lines' words on one baseline, among them اللهِ or اللهُ
    ...    ("haraka"), or three words or more that end in لا with a mark on its lam ("lam").
    [Arguments]    ${font: str}    ${among: str}
    ${s}=    Baseline Spread    .text.reading
    Should Be True    ${s}[lines] > 0    no line with two words measured
    IF    $among == "lam"
        Should Be True    len($s["lam"]) >= 3    ${s}[lam]
    ELSE
        ${haraka}=    Evaluate    any(__import__("re").match(r"^الل\\W*ه[\\u064b-\\u0652]", w) for w in $s["final"])
        Should Be True    ${haraka}    ${s}[final]
    END
    Should Be True    ${s}[px] <= ${TOLERANCE}    ${font}: ${s}[words] by ${s}[px] px

Wait Until The Fonts Are Loaded
    [Documentation]    The page's fonts are loaded (document.fonts.ready), and two frames are painted with them.
    Execute Async Javascript
    ...    const done = arguments[arguments.length - 1];
    ...    document.fonts.ready.then(() => requestAnimationFrame(() => requestAnimationFrame(() => done())));
