//! Labs › Name speakers strings: the Labs card and the editor.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("Name speakers", ["Nazwij rozmówców", "为发言人命名", "話者に名前を付ける", "Sprecher benennen", "Nombrar interlocutores", "Назвати мовців"]),
    ("Give the speakers in a finished meeting their real names, and join two that are the same person", ["Nadaj rozmówcom w zakończonym spotkaniu prawdziwe imiona i połącz dwóch, którzy są tą samą osobą", "为已结束会议中的发言人填写真实姓名，并合并其实是同一人的两位发言人", "終了した会議の話者に実名を付け、同じ人だった二人の話者を一人にまとめます", "Sprechern in einem beendeten Meeting ihre echten Namen geben und zwei zusammenführen, die dieselbe Person sind", "Pon su nombre real a los interlocutores de una reunión terminada y une a dos que sean la misma persona", "Дайте мовцям завершеної зустрічі справжні імена й об’єднайте двох, якщо це та сама людина"]),
];

#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[
    ("Name speakers", "Nommer les intervenants"),
    ("Give the speakers in a finished meeting their real names, and join two that are the same person", "Donnez leur vrai nom aux intervenants d’une réunion terminée et réunissez-en deux qui sont la même personne"),
];

#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("Name speakers", "Nomear participantes"),
    ("Give the speakers in a finished meeting their real names, and join two that are the same person", "Dê aos participantes de uma reunião encerrada seus nomes reais e junte dois que sejam a mesma pessoa"),
];

#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("Name speakers", "Имена говорящих"),
    ("Give the speakers in a finished meeting their real names, and join two that are the same person", "Дайте говорящим в завершённой встрече настоящие имена и объедините двоих, если это один человек"),
];

#[rustfmt::skip]
pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("Name speakers", "Beszélők elnevezése"),
    ("Give the speakers in a finished meeting their real names, and join two that are the same person", "Adj valódi nevet egy befejezett megbeszélés beszélőinek, és vonj össze kettőt, ha ugyanaz a személy"),
];

#[rustfmt::skip]
pub(super) const TURKISH: &[(&str, &str)] = &[
    ("Name speakers", "Konuşmacıları adlandır"),
    ("Give the speakers in a finished meeting their real names, and join two that are the same person", "Biten bir toplantıdaki konuşmacılara gerçek adlarını verin ve aynı kişi olan ikisini birleştirin"),
];

#[rustfmt::skip]
pub(super) const ITALIAN: &[(&str, &str)] = &[
    ("Name speakers", "Assegna nomi agli interlocutori"),
    ("Give the speakers in a finished meeting their real names, and join two that are the same person", "Dai agli interlocutori di una riunione terminata il loro vero nome e unisci i due che sono la stessa persona"),
];

#[rustfmt::skip]
pub(super) const DUTCH: &[(&str, &str)] = &[
    ("Name speakers", "Sprekers benoemen"),
    ("Give the speakers in a finished meeting their real names, and join two that are the same person", "Geef de sprekers in een afgelopen vergadering hun echte naam en voeg er twee samen die dezelfde persoon zijn"),
];
