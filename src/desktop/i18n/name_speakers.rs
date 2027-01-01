//! Labs › Name speakers strings: the Labs card and the editor.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Name speakers", ["Nazwij rozmówców", "为发言人命名", "話者に名前を付ける", "Sprecher benennen", "Nombrar interlocutores", "Назвати мовців"]),
    ("Give the speakers in a finished meeting their real names, and join two that are the same person", ["Nadaj rozmówcom w zakończonym spotkaniu prawdziwe imiona i połącz dwóch, którzy są tą samą osobą", "为已结束会议中的发言人填写真实姓名，并合并其实是同一人的两位发言人", "終了した会議の話者に実名を付け、同じ人だった二人の話者を一人にまとめます", "Sprechern in einem beendeten Meeting ihre echten Namen geben und zwei zusammenführen, die dieselbe Person sind", "Pon su nombre real a los interlocutores de una reunión terminada y une a dos que sean la misma persona", "Дайте мовцям завершеної зустрічі справжні імена й об’єднайте двох, якщо це та сама людина"]),
    ("Name speakers…", ["Nazwij rozmówców…", "为发言人命名…", "話者に名前を付ける…", "Sprecher benennen…", "Nombrar interlocutores…", "Назвати мовців…"]),
    ("Clear a name to bring back the label beside it. Two speakers with the same name become one.", ["Wyczyść imię, aby przywrócić etykietę obok. Dwóch rozmówców o tym samym imieniu staje się jednym.", "清空姓名即可恢复旁边的标签。同名的两位发言人会合并为一位。", "名前を消すと横のラベルに戻ります。同じ名前の話者は一人にまとまります。", "Lösche einen Namen, um die Bezeichnung daneben zurückzuholen. Zwei Sprecher mit demselben Namen werden zu einem.", "Borra un nombre para recuperar la etiqueta de al lado. Dos interlocutores con el mismo nombre se convierten en uno.", "Очистіть ім’я, щоб повернути позначку поруч. Двоє мовців з однаковим ім’ям стають одним."]),
    ("Hex uses this label itself. Type another name.", ["Hex sam używa tej etykiety. Wpisz inne imię.", "Hex 自身使用此标签，请输入其他姓名。", "これは Hex が使うラベルです。別の名前を入力してください。", "Hex verwendet diese Bezeichnung selbst. Gib einen anderen Namen ein.", "Hex ya usa esta etiqueta. Escribe otro nombre.", "Hex сам використовує цю позначку. Введіть інше ім’я."]),
    ("Nothing in this name would show. Type another.", ["Nic z tej nazwy nie byłoby widoczne. Wpisz inną.", "此姓名没有可显示的内容，请重新输入。", "この名前には表示できる文字がありません。別の名前を入力してください。", "Von diesem Namen wäre nichts zu sehen. Gib einen anderen ein.", "Nada de este nombre sería visible. Escribe otro.", "У цьому імені немає нічого видимого. Введіть інше."]),
    ("Hex is still working on this meeting. Try again soon.", ["Hex nadal pracuje nad tym spotkaniem. Spróbuj ponownie za chwilę.", "Hex 仍在处理此会议，请稍后再试。", "Hex はまだこの会議を処理しています。少し待ってからもう一度お試しください。", "Hex arbeitet noch an diesem Meeting. Versuche es gleich noch einmal.", "Hex todavía está trabajando en esta reunión. Inténtalo de nuevo en un momento.", "Hex ще працює над цією зустріччю. Спробуйте трохи згодом."]),
    ("The transcript or its names changed. Cancel and open this again.", ["Transkrypcja lub imiona się zmieniły. Anuluj i otwórz ponownie.", "转写内容或姓名已更改。请取消后重新打开。", "文字起こしまたは名前が変更されました。キャンセルして開き直してください。", "Das Transkript oder seine Namen haben sich geändert. Brich ab und öffne dies erneut.", "La transcripción o sus nombres cambiaron. Cancela y vuelve a abrir esto.", "Транскрипт або імена змінилися. Скасуйте й відкрийте знову."]),
    ("Names saved", ["Imiona zapisane", "姓名已保存", "名前を保存しました", "Namen gespeichert", "Nombres guardados", "Імена збережено"]),
    ("The exported Markdown was edited or removed, so Hex left it alone.", ["Wyeksportowany plik Markdown został zmieniony lub usunięty, więc Hex go nie ruszył.", "导出的 Markdown 已被编辑或移除，因此 Hex 未作改动。", "書き出した Markdown は編集または削除されていたため、Hex は変更しませんでした。", "Das exportierte Markdown wurde bearbeitet oder entfernt, daher hat Hex es nicht angerührt.", "El Markdown exportado se editó o se quitó, así que Hex no lo tocó.", "Експортований Markdown змінено або вилучено, тому Hex його не чіпав."]),
    ("Written before the names changed.", ["Napisane przed zmianą imion.", "撰写于姓名更改之前。", "名前を変更する前に書かれたものです。", "Vor der Änderung der Namen geschrieben.", "Escrito antes de cambiar los nombres.", "Написано до зміни імен."]),
];

#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Name speakers", "Nommer les intervenants"),
    ("Give the speakers in a finished meeting their real names, and join two that are the same person", "Donnez leur vrai nom aux intervenants d’une réunion terminée et réunissez-en deux qui sont la même personne"),
    ("Name speakers…", "Nommer les intervenants…"),
    ("Clear a name to bring back the label beside it. Two speakers with the same name become one.", "Effacez un nom pour retrouver l’étiquette à côté. Deux intervenants du même nom n’en font plus qu’un."),
    ("Hex uses this label itself. Type another name.", "Hex utilise déjà cette étiquette. Saisissez un autre nom."),
    ("Nothing in this name would show. Type another.", "Rien dans ce nom ne serait visible. Saisissez-en un autre."),
    ("Hex is still working on this meeting. Try again soon.", "Hex travaille encore sur cette réunion. Réessayez dans un instant."),
    ("The transcript or its names changed. Cancel and open this again.", "La transcription ou ses noms ont changé. Annulez et rouvrez cette vue."),
    ("Names saved", "Noms enregistrés"),
    ("The exported Markdown was edited or removed, so Hex left it alone.", "Le Markdown exporté a été modifié ou supprimé, Hex n’y a donc pas touché."),
    ("Written before the names changed.", "Rédigé avant le changement des noms."),
];

#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Name speakers", "Nomear participantes"),
    ("Give the speakers in a finished meeting their real names, and join two that are the same person", "Dê aos participantes de uma reunião encerrada seus nomes reais e junte dois que sejam a mesma pessoa"),
    ("Name speakers…", "Nomear participantes…"),
    ("Clear a name to bring back the label beside it. Two speakers with the same name become one.", "Apague um nome para trazer de volta o rótulo ao lado. Dois participantes com o mesmo nome viram um só."),
    ("Hex uses this label itself. Type another name.", "O Hex já usa este rótulo. Digite outro nome."),
    ("Nothing in this name would show. Type another.", "Nada neste nome ficaria visível. Digite outro."),
    ("Hex is still working on this meeting. Try again soon.", "O Hex ainda está trabalhando nesta reunião. Tente de novo em instantes."),
    ("The transcript or its names changed. Cancel and open this again.", "A transcrição ou os nomes mudaram. Cancele e abra de novo."),
    ("Names saved", "Nomes salvos"),
    ("The exported Markdown was edited or removed, so Hex left it alone.", "O Markdown exportado foi editado ou removido, então o Hex não mexeu nele."),
    ("Written before the names changed.", "Escrito antes de os nomes mudarem."),
];

#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Name speakers", "Имена говорящих"),
    ("Give the speakers in a finished meeting their real names, and join two that are the same person", "Дайте говорящим в завершённой встрече настоящие имена и объедините двоих, если это один человек"),
    ("Name speakers…", "Указать имена…"),
    ("Clear a name to bring back the label beside it. Two speakers with the same name become one.", "Очистите имя, чтобы вернуть метку рядом. Двое говорящих с одинаковым именем становятся одним."),
    ("Hex uses this label itself. Type another name.", "Hex сам использует эту метку. Введите другое имя."),
    ("Nothing in this name would show. Type another.", "В этом имени нечего показать. Введите другое."),
    ("Hex is still working on this meeting. Try again soon.", "Hex ещё работает над этой встречей. Повторите попытку чуть позже."),
    ("The transcript or its names changed. Cancel and open this again.", "Расшифровка или имена изменились. Отмените и откройте снова."),
    ("Names saved", "Имена сохранены"),
    ("The exported Markdown was edited or removed, so Hex left it alone.", "Экспортированный Markdown изменён или удалён, поэтому Hex его не тронул."),
    ("Written before the names changed.", "Написано до изменения имён."),
];

#[rustfmt::skip]
pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Name speakers", "Beszélők elnevezése"),
    ("Give the speakers in a finished meeting their real names, and join two that are the same person", "Adj valódi nevet egy befejezett megbeszélés beszélőinek, és vonj össze kettőt, ha ugyanaz a személy"),
    ("Name speakers…", "Beszélők elnevezése…"),
    ("Clear a name to bring back the label beside it. Two speakers with the same name become one.", "Töröld a nevet a mellette lévő címke visszaállításához. Két azonos nevű beszélőből egy lesz."),
    ("Hex uses this label itself. Type another name.", "Ezt a címkét maga a Hex használja. Írj be másik nevet."),
    ("Nothing in this name would show. Type another.", "Ebből a névből semmi sem látszana. Írj be másikat."),
    ("Hex is still working on this meeting. Try again soon.", "A Hex még dolgozik ezen a megbeszélésen. Próbáld újra hamarosan."),
    ("The transcript or its names changed. Cancel and open this again.", "Az átirat vagy a nevek megváltoztak. Lépj ki, és nyisd meg újra."),
    ("Names saved", "Nevek mentve"),
    ("The exported Markdown was edited or removed, so Hex left it alone.", "Az exportált Markdownt szerkesztették vagy eltávolították, ezért a Hex nem nyúlt hozzá."),
    ("Written before the names changed.", "A nevek módosítása előtt készült."),
];

#[rustfmt::skip]
pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Name speakers", "Konuşmacıları adlandır"),
    ("Give the speakers in a finished meeting their real names, and join two that are the same person", "Biten bir toplantıdaki konuşmacılara gerçek adlarını verin ve aynı kişi olan ikisini birleştirin"),
    ("Name speakers…", "Konuşmacıları adlandır…"),
    ("Clear a name to bring back the label beside it. Two speakers with the same name become one.", "Yanındaki etiketi geri getirmek için adı silin. Aynı ada sahip iki konuşmacı tek kişi olur."),
    ("Hex uses this label itself. Type another name.", "Hex bu etiketi kendisi kullanıyor. Başka bir ad yazın."),
    ("Nothing in this name would show. Type another.", "Bu adda görünecek bir şey yok. Başka bir ad yazın."),
    ("Hex is still working on this meeting. Try again soon.", "Hex hâlâ bu toplantı üzerinde çalışıyor. Birazdan yeniden deneyin."),
    ("The transcript or its names changed. Cancel and open this again.", "Döküm veya adlar değişti. İptal edip yeniden açın."),
    ("Names saved", "Adlar kaydedildi"),
    ("The exported Markdown was edited or removed, so Hex left it alone.", "Dışa aktarılan Markdown düzenlenmiş veya kaldırılmış, bu yüzden Hex ona dokunmadı."),
    ("Written before the names changed.", "Adlar değişmeden önce yazıldı."),
];

#[rustfmt::skip]
pub(super) const ITALIAN: &[(&str, &str)] = &[
    ("Name speakers", "Assegna nomi agli interlocutori"),
    ("Give the speakers in a finished meeting their real names, and join two that are the same person", "Dai agli interlocutori di una riunione terminata il loro vero nome e unisci i due che sono la stessa persona"),
    ("Name speakers…", "Assegna nomi agli interlocutori…"),
    ("Clear a name to bring back the label beside it. Two speakers with the same name become one.", "Cancella un nome per ripristinare l’etichetta accanto. Due interlocutori con lo stesso nome diventano uno."),
    ("Hex uses this label itself. Type another name.", "Hex usa già questa etichetta. Scrivi un altro nome."),
    ("Nothing in this name would show. Type another.", "Di questo nome non si vedrebbe nulla. Scrivine un altro."),
    ("Hex is still working on this meeting. Try again soon.", "Hex sta ancora lavorando a questa riunione. Riprova tra poco."),
    ("The transcript or its names changed. Cancel and open this again.", "La trascrizione o i nomi sono cambiati. Annulla e riapri."),
    ("Names saved", "Nomi salvati"),
    ("The exported Markdown was edited or removed, so Hex left it alone.", "Il Markdown esportato è stato modificato o rimosso, quindi Hex non l’ha toccato."),
    ("Written before the names changed.", "Scritto prima che i nomi cambiassero."),
];

#[rustfmt::skip]
pub(super) const DUTCH: &[(&str, &str)] = &[
    ("Name speakers", "Sprekers benoemen"),
    ("Give the speakers in a finished meeting their real names, and join two that are the same person", "Geef de sprekers in een afgelopen vergadering hun echte naam en voeg er twee samen die dezelfde persoon zijn"),
    ("Name speakers…", "Sprekers benoemen…"),
    ("Clear a name to bring back the label beside it. Two speakers with the same name become one.", "Wis een naam om het label ernaast terug te krijgen. Twee sprekers met dezelfde naam worden er één."),
    ("Hex uses this label itself. Type another name.", "Hex gebruikt dit label zelf. Typ een andere naam."),
    ("Nothing in this name would show. Type another.", "Van deze naam zou niets te zien zijn. Typ een andere."),
    ("Hex is still working on this meeting. Try again soon.", "Hex is nog met deze vergadering bezig. Probeer het zo opnieuw."),
    ("The transcript or its names changed. Cancel and open this again.", "Het transcript of de namen zijn gewijzigd. Annuleer en open dit opnieuw."),
    ("Names saved", "Namen opgeslagen"),
    ("The exported Markdown was edited or removed, so Hex left it alone.", "De geëxporteerde Markdown is bewerkt of verwijderd, dus Hex heeft er niets aan gedaan."),
    ("Written before the names changed.", "Geschreven voordat de namen veranderden."),
];
