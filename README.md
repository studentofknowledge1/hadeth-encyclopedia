<div dir="rtl">

# موسوعة طالب الحديث

موسوعة طالب الحديث برنامج لدراسة الحديث وعلومه.

يعمل على جهازك بلا اتصال بالشبكة، ولا يحتاج إلى حساب، ولا يرسل شيئًا.

<table>
<tr>
<td width="50%"><img src="pictures/hadith.png" alt="حديث في القارئ وتحته خدماته"><br>الحديث وخدماته</td>
<td width="50%"><img src="pictures/search.png" alt="نتائج البحث عن كلمة النية"><br>البحث</td>
</tr>
<tr>
<td colspan="2"><img src="pictures/texts.png" alt="شجرة المتون: روايات الحديث بأسانيدها، وتحت ما اختلف من ألفاظها خط"><br>التخريج: شجرة المتون، وتحت ما اختلف من الألفاظ خط</td>
</tr>
<tr>
<td><img src="pictures/chains.png" alt="شجرة أسانيد حديث إنما الأعمال بالنيات"><br>شجرة الأسانيد</td>
<td><img src="pictures/topics.png" alt="المواضيع الرئيسة وما تحتها"><br>المواضيع</td>
</tr>
<tr>
<td><img src="pictures/narrator.png" alt="صفحة الإمام مالك في قائمة الرواة، بالسمة الداكنة"><br>الرواة (السمة الداكنة)</td>
<td><img src="pictures/books.png" alt="قائمة كتب الحديث"><br>الكتب</td>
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

## التثبيت

الملفات في صفحة التنزيل:

<code dir="ltr">https://github.com/studentofknowledge1/hadeth-encyclopedia/releases</code>

حجم الملف نحو ٦٠٠ ميغابايت، ويحتاج البرنامج بعد تثبيته وتجهيزه إلى نحو ٢ غيغابايت. وهو للأجهزة ذات المعالج <code dir="ltr">x86_64</code>.

| النظام | الملف | الأمر أو الخطوات |
|---|---|---|
| Windows | <code dir="ltr">talib_&lt;version&gt;_x64-setup.exe</code> | افتح الملف. إن حذّرك Windows من برنامج غير معروف، لأن المثبّت غير موقّع، فاضغط <code dir="ltr">More info</code> ثم <code dir="ltr">Run anyway</code>. ثم اتبع الصفحات. لا يحتاج إلى كلمة مرور، ولا إلى الشبكة إلا إن لم يكن <code dir="ltr">WebView2</code> في الجهاز. |
| Debian 12<br>Ubuntu 22.04<br>وما بعدهما | <code dir="ltr">talib_&lt;version&gt;_amd64.deb</code> | <code dir="ltr">sudo apt install ./talib_&#42;_amd64.deb</code> |
| Fedora | <code dir="ltr">talib-&lt;version&gt;-1.x86_64.rpm</code> | <code dir="ltr">sudo dnf install ./talib-&#42;.x86_64.rpm</code> |
| Arch | <code dir="ltr">talib-hadith-bin-&lt;version&gt;-1-x86_64.pkg.tar.zst</code> | <code dir="ltr">sudo pacman -U talib-hadith-bin-&#42;-x86_64.pkg.tar.zst</code> |
| غيرها من Linux | <code dir="ltr">talib_&lt;version&gt;_amd64.AppImage</code> | <code dir="ltr">chmod +x talib_&#42;.AppImage</code> ثم <code dir="ltr">./talib_&#42;.AppImage</code> |

تُكتب الأوامر في المجلد الذي نزّلت فيه الملف. ثم تجد البرنامج في قائمة البرامج باسم «موسوعة طالب الحديث»، إلا ملف <code dir="ltr">AppImage</code> فيُفتح من مكانه.

**التشغيل الأول** يجهّز المحتوى في دقيقة أو دقيقتين، ويُظهر تقدّمه. وبعد ذلك يفتح البرنامج فورًا.

## بياناتك

تعليقاتك وتصنيفاتها ومجالات بحثك في ملف واحد، هو <code dir="ltr">user.db</code>:

| النظام | المجلد |
|---|---|
| Linux | <code dir="ltr">~/.local/share/org.talib.hadith</code> |
| Windows | <code dir="ltr">%APPDATA%\org.talib.hadith</code> |
| macOS | <code dir="ltr">~/Library/Application Support/org.talib.hadith</code> |

**النسخة الاحتياطية:** افتح «التعليقات والمجالات»، واضغط «حفظ نسخة احتياطية». تُحفظ في ملف واحد، ومعها إعداداتك ومواضع قراءتك وعمليات بحثك السابقة. وزر «استعادة نسخة» في المكان نفسه يعيدها، على هذا الجهاز أو غيره.

إزالة البرنامج لا تحذف بياناتك. وفي Windows يسألك المزيل عنها، فلا يحذفها إلا إن اخترت ذلك.

## أخطاء معروفة، والإبلاغ عن خطأ

في البيانات أخطاء معروفة: بعض الرواة مكرر، وبعض النصوص مربوط خطأً براوٍ أو بموضوع، وهي قيد المراجعة.

إن رأيت خطأ فاضغط «بلّغ عن مشكلة» في أعلى النافذة، وانسخ البلاغ وأرسله مع وصف ما رأيت إلى:

<code dir="ltr">https://github.com/studentofknowledge1/hadeth-encyclopedia/issues</code>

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

A desktop program for studying hadith and its sciences. Its interface and its texts are in Arabic. It works offline, needs
no account and sends nothing.

It has 33 books of hadith and 57 books of commentary, takhreej, narrator criticism and the like; under each hadith its
chain, commentary, takhreej, supporting texts, judgments and topics, where there are any; search by word, stem or root; the
tree of a hadith's chains; the tree of its texts, with the words that differ underlined; 21,994 topics; the narrators, with their biographies, teachers and students; and your own comments.

**Install.** Download the file for your system from `https://github.com/studentofknowledge1/hadeth-encyclopedia/releases` (about 600 MB; about 2 GB of disk once
prepared; `x86_64` only). The table above has the commands. On Windows, if a warning about an unknown program appears (the
installer is not signed), choose `More info`, then `Run anyway`. The first start prepares the content in a minute or two.

**Your data** is `user.db`, in `~/.local/share/org.talib.hadith` on Linux, `%APPDATA%\org.talib.hadith` on Windows and
`~/Library/Application Support/org.talib.hadith` on macOS. To back it up or restore it, use the two buttons below. Removing
the program leaves it, unless on Windows you tick the uninstaller's box.

**Known faults of the data.** Some narrators are there twice, and some texts are linked to the wrong narrator or topic;
these are under review. To report a fault, press the report button at the top of the window, copy the report and send it
with a description to `https://github.com/studentofknowledge1/hadeth-encyclopedia/issues`.

| To | Press | Where |
|---|---|---|
| save a backup | حفظ نسخة احتياطية | التعليقات والمجالات |
| restore a backup | استعادة نسخة | التعليقات والمجالات |
| report a fault | بلّغ عن مشكلة | the top of the window |

**Licence.** GPL-3.0-only. The fonts Noto Naskh Arabic (changed), Amiri and Kitab are under the OFL 1.1, Nazli (changed)
under the GPL, and PrimeIcons under the MIT licence.

**For developers.** Building from source, the tests and the releases: [docs/development.md](docs/development.md).
