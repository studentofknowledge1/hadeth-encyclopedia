[English](#talib-al-hadith)

<div dir="rtl">

# موسوعة طالب الحديث

موسوعة طالب الحديث برنامج لدراسة الحديث وعلومه.

يعمل على جهازك بلا اتصال بالشبكة، ولا يحتاج إلى حساب، ولا يرسل شيئًا من بياناتك. ولا يستعمل الشبكة إلا ليرى هل صدر إصدار أحدث: مرة واحدة عند أول تشغيل، وكلما ضغطت «التحقق من التحديثات» في أعلى النافذة. وفي Android ينزّل محتواه مرة واحدة عند أول تشغيل، ولا يتحقق من التحديثات إلا إن ضغطت الزر.

## تنزيل البرنامج | Download

<a href="https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/latest"><img src="pictures/download-ar.png" alt="تنزيل البرنامج" width="435"></a>

| النظام | الملف | التثبيت |
|---|---|---|
| **Windows** | <a href="https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/download/v1.0.3/talib_1.0.3_x64-setup.exe"><code dir="ltr">talib_1.0.3_x64-setup.exe</code></a> | افتح الملف واتبع الصفحات. إن حذّرك Windows من برنامج غير معروف، لأن المثبّت غير موقّع، فاضغط <code dir="ltr">More info</code> ثم <code dir="ltr">Run anyway</code>. ولا يحتاج التثبيت إلى الشبكة إلا إن لم يكن <code dir="ltr">WebView2</code> في الجهاز. |
| **Debian 12 وUbuntu 22.04**<br>وما بعدهما | <a href="https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/download/v1.0.3/talib_1.0.3_amd64.deb"><code dir="ltr">talib_1.0.3_amd64.deb</code></a> | <code dir="ltr">sudo apt install ./talib_1.0.3_amd64.deb</code> |
| **Fedora** | <a href="https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/download/v1.0.3/talib-1.0.3-1.x86_64.rpm"><code dir="ltr">talib-1.0.3-1.x86_64.rpm</code></a> | <code dir="ltr">sudo dnf install ./talib-1.0.3-1.x86_64.rpm</code> |
| **Arch** | <a href="https://aur.archlinux.org/packages/talib-hadith-bin"><code dir="ltr">talib-hadith-bin</code></a> في <code dir="ltr">AUR</code> | <code dir="ltr">yay -S talib-hadith-bin</code><br>هذا الأمر وحده يكفي، بلا تنزيل ملف قبله، ثم يصلك الجديد مع تحديثات النظام: <code dir="ltr">yay -Syu</code>.<br>وبلا <code dir="ltr">yay</code>: نزّل <a href="https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/download/v1.0.3/talib-hadith-bin-1.0.3-1-x86_64.pkg.tar.zst">الملف</a>، ثم <code dir="ltr">sudo pacman -U talib-hadith-bin-1.0.3-1-x86_64.pkg.tar.zst</code> |
| **غيرها من Linux** | <a href="https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/download/v1.0.3/talib_1.0.3_amd64.AppImage"><code dir="ltr">talib_1.0.3_amd64.AppImage</code></a> | <code dir="ltr">chmod +x talib_1.0.3_amd64.AppImage</code> ثم <code dir="ltr">./talib_1.0.3_amd64.AppImage</code> |
| **Android 10**<br>وما بعده | <a href="https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/download/v1.0.3/talib_1.0.3_android-arm64.apk"><code dir="ltr">talib_1.0.3_android-arm64.apk</code></a> | افتح الملف في الهاتف أو الجهاز اللوحي، واسمح بالتثبيت من المتصفح أو مدير الملفات إن سألك النظام. |

الزر الأخضر <code dir="ltr">Code</code> وملف <code dir="ltr">Source code (zip)</code> فيهما الشيفرة المصدرية للمبرمجين، لا البرنامج نفسه.

**في Windows وLinux:** الحجم نحو ٦٠٠ ميغابايت، ويحتاج بعد التجهيز إلى نحو ٢ غيغابايت، على الأجهزة ذات المعالج <code dir="ltr">x86_64</code>. تُكتب الأوامر في المجلد الذي نزّلت فيه الملف. والتشغيل الأول يجهّز المحتوى في دقيقة أو دقيقتين، وبعده يفتح البرنامج فورًا. وتجده في قائمة البرامج باسم «موسوعة طالب الحديث»، إلا ملف <code dir="ltr">AppImage</code> فيُفتح من مكانه.

**في Android:** حجم الملف نحو ٢٦ ميغابايت، على الأجهزة ذات المعالج <code dir="ltr">arm64</code>. وعند أول تشغيل ينزّل البرنامج محتوى الموسوعة، نحو ٦٠٠ ميغابايت، ثم يجهّزه في دقائق، ويحتاج لذلك إلى نحو ٢٫١ غيغابايت خالية، يبقى منها مشغولًا نحو ١٫٥. وبعدها يعمل بلا شبكة. ويحتاج إلى <code dir="ltr">Android System WebView</code>، وهو من أجزاء النظام، بالإصدار ١١٤ أو ما بعده؛ فإن كان أقدم أخبرك البرنامج أن تحدّثه. وهذه أول نسخة لـAndroid، وبعض الشاشات، كشجرة الأسانيد، أوضح على شاشة كبيرة.

<table>
<tr>
<td colspan="3" width="50%"><img src="pictures/hadith.png" alt="حديث في القارئ وتحته خدماته"><br>الحديث وخدماته</td>
<td colspan="3" width="50%"><img src="pictures/search.png" alt="نتائج البحث عن كلمة النية"><br>البحث</td>
</tr>
<tr>
<td colspan="6"><img src="pictures/texts.png" alt="شجرة المتون: روايات الحديث بأسانيدها، وتحت ما اختلف من ألفاظها خط"><br>التخريج: شجرة المتون، وتحت ما اختلف من الألفاظ خط</td>
</tr>
<tr>
<td colspan="6"><img src="pictures/chains.png" alt="شجرة أسانيد حديث إنما الأعمال بالنيات"><br>شجرة الأسانيد</td>
</tr>
<tr>
<td colspan="2" width="33%"><img src="pictures/topics.png" alt="المواضيع الرئيسة وما تحتها"><br>المواضيع</td>
<td colspan="2" width="33%"><img src="pictures/narrator.png" alt="صفحة الإمام مالك في قائمة الرواة، بالسمة الداكنة"><br>الرواة (السمة الداكنة)</td>
<td colspan="2" width="33%"><img src="pictures/books.png" alt="قائمة كتب الحديث"><br>الكتب</td>
</tr>
<tr>
<td colspan="2" width="33%"><img src="pictures/phone-hadith.png" alt="حديث في القارئ على هاتف Android"><br>الحديث على الهاتف</td>
<td colspan="2" width="33%"><img src="pictures/phone-search.png" alt="نتائج البحث على هاتف Android"><br>البحث على الهاتف</td>
<td colspan="2" width="33%"><img src="pictures/phone-topics.png" alt="المواضيع الرئيسة على هاتف Android"><br>المواضيع على الهاتف</td>
</tr>
</table>

## ما فيه

- **الكتب:** ٣٣ كتابًا من كتب الحديث، و٥٧ من كتب الشروح والتخريج والرجال والعلل وغيرها، تُقرأ بفهارسها.
- **الحديث وخدماته:** تحت الحديث إسناده وشرحه وتخريجه وشواهده والحكم عليه وغريبه ومواضيعه، ما وُجد منها.
- **البحث:** باللفظ أو الجذع أو الجذر، في كل الكتب أو في كتب تختارها.
- **شجرة الأسانيد:** طرق الحديث في كتب الموسوعة، ومدارها، ودرجة كل راوٍ بلون.
- **شجرة المتون:** في «التخريج»، روايات الحديث كلٌّ عند سندها، وتحت كل لفظ ليس في متن الحديث خط، فترى من زاد ماذا.
- **المواضيع:** ٢١٬٩٩٤ موضوعًا في شجرة، وتحت كل موضوع نصوصه.
- **الرواة:** تراجمهم وشيوخهم وتلاميذهم ورواياتهم وأقوال العلماء فيهم.
- **ولعملك أنت:** تعليقات على الأحاديث في تصنيفات، ونسخ الحديث بمرجعه، وطباعته.

## بياناتك

تعليقاتك وتصنيفاتها ومجالات بحثك في ملف واحد، هو <code dir="ltr">user.db</code>:

| النظام | المجلد |
|---|---|
| Linux | <code dir="ltr">~/.local/share/org.talib.hadith</code> |
| Windows | <code dir="ltr">%APPDATA%\org.talib.hadith</code> |
| Android | داخل البرنامج، ولا يصل إليه غيره |

**النسخة الاحتياطية:** افتح «التعليقات والمجالات»، واضغط «حفظ نسخة احتياطية». تُحفظ في ملف واحد، ومعها إعداداتك ومواضع قراءتك وعمليات بحثك السابقة. وزر «استعادة نسخة» في المكان نفسه يعيدها، على هذا الجهاز أو غيره.

إزالة البرنامج في Linux وWindows لا تحذف بياناتك. وفي Windows يسألك المزيل عنها، فلا يحذفها إلا إن اخترت ذلك. **أما في Android فإزالة البرنامج تحذفها**، فاحفظ نسخة احتياطية قبلها.

## أخطاء معروفة، والإبلاغ عن خطأ

في البيانات أخطاء معروفة: بعض الرواة مكرر، وبعض النصوص مربوط خطأً براوٍ أو بموضوع، وهي قيد المراجعة.

إن رأيت خطأ فاضغط «بلّغ عن مشكلة» في أعلى النافذة، وانسخ البلاغ وأرسله مع وصف ما رأيت إلى:

<a href="https://github.com/studentofknowledge1/hadeth-encyclopedia/issues"><code dir="ltr">https://github.com/studentofknowledge1/hadeth-encyclopedia/issues</code></a>

في البلاغ آخر ما فتحته من النصوص وما بحثت عنه منذ بدأ البرنامج، وليس فيه شيء من بياناتك الخاصة. ولا يرسله البرنامج بنفسه.

## الرخصة

البرنامج حر، برخصة <code dir="ltr">GPL-3.0</code>، ونصها في الملف <code dir="ltr">LICENSE</code>. وفيه خطوط وأيقونات لغيرنا:

| الخط أو الأيقونات | الرخصة |
|---|---|
| Noto Naskh Arabic (معدّل لهذا البرنامج) | OFL 1.1 |
| Amiri | OFL 1.1 |
| Kitab | OFL 1.1 |
| Nazli (معدّل لهذا البرنامج) | GPL |
| PrimeIcons 7 | MIT |

نصوص هذه الرخص في <code dir="ltr">app/ui/src/fonts</code>، وتُثبَّت مع البرنامج.

للمطوّرين: بناء البرنامج من مصدره واختباراته وإصداره في [docs/development.md](docs/development.md) (بالإنجليزية).

</div>

---

# Talib al-Hadith

A program for studying hadith and its sciences, for Windows, Linux and Android. Its interface and its texts are in Arabic. It works offline, needs
no account and sends nothing of yours. It uses the network only to see whether a newer version is out: once, at the first
start, and whenever you press «التحقق من التحديثات» at the top of the window. On Android it downloads its content once, at the
first start, and looks for a newer version only when you press the button.

## Download

<a href="https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/latest"><img src="pictures/download-en.png" alt="Download the program" width="435"></a>

| System | File | To install |
|---|---|---|
| **Windows** | [`talib_1.0.3_x64-setup.exe`](https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/download/v1.0.3/talib_1.0.3_x64-setup.exe) | Open the file and follow the pages. If Windows warns about an unknown program (the installer is not signed), choose `More info`, then `Run anyway`. It needs the network only if `WebView2` is not on the computer. |
| **Debian 12, Ubuntu 22.04** or later | [`talib_1.0.3_amd64.deb`](https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/download/v1.0.3/talib_1.0.3_amd64.deb) | `sudo apt install ./talib_1.0.3_amd64.deb` |
| **Fedora** | [`talib-1.0.3-1.x86_64.rpm`](https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/download/v1.0.3/talib-1.0.3-1.x86_64.rpm) | `sudo dnf install ./talib-1.0.3-1.x86_64.rpm` |
| **Arch** | [`talib-hadith-bin`](https://aur.archlinux.org/packages/talib-hadith-bin) on the AUR | `yay -S talib-hadith-bin`<br>This command is all you need, with no file to download first; new versions then come with `yay -Syu`.<br>Without `yay`: download [the file](https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/download/v1.0.3/talib-hadith-bin-1.0.3-1-x86_64.pkg.tar.zst), then `sudo pacman -U talib-hadith-bin-1.0.3-1-x86_64.pkg.tar.zst` |
| **Other Linux** | [`talib_1.0.3_amd64.AppImage`](https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/download/v1.0.3/talib_1.0.3_amd64.AppImage) | `chmod +x talib_1.0.3_amd64.AppImage`, then `./talib_1.0.3_amd64.AppImage` |
| **Android 10** or later | [`talib_1.0.3_android-arm64.apk`](https://github.com/studentofknowledge1/hadeth-encyclopedia/releases/download/v1.0.3/talib_1.0.3_android-arm64.apk) | Open the file on the phone or tablet, and allow the browser or the file manager to install it if the system asks. |

The green `Code` button and `Source code (zip)` give the source code, for programmers, not the program itself.

**Windows and Linux.** About 600 MB to download and about 2 GB of disk once prepared; `x86_64` only. Type the commands in the folder of the
downloaded file. The first start prepares the content in a minute or two; after that the program opens at once.
It is in the menu of programs as «موسوعة طالب الحديث»; the AppImage is opened from where it is.

**Android.** The file is about 26 MB, for `arm64` devices. At its first start the program downloads its content, about 600 MB,
and prepares it in a few minutes; that needs about 2.1 GB free, of which about 1.5 GB stay in use. After that it works offline.
It needs `Android System WebView`, a part of the system, at version 114 or later; if yours is older, the program asks you to
update it. This is the first version for Android, and some screens, such as the tree of chains, are clearer on a large one.

## What is in it

It has 33 books of hadith and 57 books of commentary, takhreej, narrator criticism and the like; under each hadith its
chain, commentary, takhreej, supporting texts, judgments and topics, where there are any; search by word, stem or root; the
tree of a hadith's chains; the tree of its texts, with the words that differ underlined; 21,994 topics; the narrators, with their biographies, teachers and students; and your own comments.

**Your data** is `user.db`, in `~/.local/share/org.talib.hadith` on Linux and `%APPDATA%\org.talib.hadith` on Windows; on
Android it is inside the program, out of reach of others. To
back it up or restore it, use the two buttons below. Removing the program leaves it, unless on Windows you tick the
uninstaller's box. **On Android, removing the program deletes your data:** save a backup first.

**Known faults of the data.** Some narrators are there twice, and some texts are linked to the wrong narrator or topic;
these are under review. To report a fault, press the report button at the top of the window, copy the report and send it
with a description to <https://github.com/studentofknowledge1/hadeth-encyclopedia/issues>.

| To | Press | Where |
|---|---|---|
| save a backup | حفظ نسخة احتياطية | التعليقات والمجالات |
| restore a backup | استعادة نسخة | التعليقات والمجالات |
| report a fault | بلّغ عن مشكلة | the top of the window |

**Licence.** GPL-3.0-only. The fonts Noto Naskh Arabic (changed), Amiri and Kitab are under the OFL 1.1, Nazli (changed)
under the GPL, and PrimeIcons under the MIT licence.

**For developers.** Building from source, the tests and the releases: [docs/development.md](docs/development.md).
