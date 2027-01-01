//! Labs › In-person speakers strings: the Labs card.
//!
//! Not yet reviewed by native speakers, like their neighbouring tables.

/// Columns: Polish, Chinese (Simplified), Japanese, German, Spanish, Ukrainian.
#[rustfmt::skip]
pub(super) const TRANSLATIONS: &[(&str, [&str; 6])] = &[
    ("In-person speakers", ["Rozmówcy na miejscu", "现场发言人", "対面会議の話者", "Sprecher im Raum", "Interlocutores presenciales", "Мовці в кімнаті"]),
    ("Tell the people around one microphone apart by voice when an in-person meeting ends, as Speaker 1, Speaker 2, and so on, matched on this device", ["Po zakończeniu spotkania na miejscu rozróżnia po głosie osoby przy jednym mikrofonie jako Rozmówca 1, Rozmówca 2 itd., lokalnie na tym urządzeniu", "现场会议结束后，在本设备上按声音区分同一麦克风周围的人，标为发言人 1、发言人 2 等", "対面の会議が終わると、1 本のマイクを囲む人を声で区別し、このデバイス上で話者 1、話者 2 のように表示します", "Nach einem Treffen vor Ort die Personen um ein Mikrofon auf diesem Gerät anhand ihrer Stimme als Sprecher 1, Sprecher 2 usw. unterscheiden", "Al terminar una reunión presencial, distingue por la voz a las personas en torno a un micrófono como Interlocutor 1, Interlocutor 2, etc., en este dispositivo", "Після особистої зустрічі розрізняє за голосом людей навколо одного мікрофона як Мовець 1, Мовець 2 тощо на цьому пристрої"]),
];

#[rustfmt::skip]
pub(super) const FRENCH: &[(&str, &str)] = &[
    ("In-person speakers", "Intervenants en présentiel"),
    ("Tell the people around one microphone apart by voice when an in-person meeting ends, as Speaker 1, Speaker 2, and so on, matched on this device", "À la fin d’une réunion en présentiel, distingue par la voix les personnes autour d’un même micro sous la forme Intervenant 1, Intervenant 2, etc., sur cet appareil"),
];

#[rustfmt::skip]
pub(super) const PORTUGUESE: &[(&str, &str)] = &[
    ("In-person speakers", "Participantes presenciais"),
    ("Tell the people around one microphone apart by voice when an in-person meeting ends, as Speaker 1, Speaker 2, and so on, matched on this device", "Ao fim de uma reunião presencial, diferencia pela voz as pessoas em volta de um microfone como Participante 1, Participante 2 e assim por diante, neste dispositivo"),
];

#[rustfmt::skip]
pub(super) const RUSSIAN: &[(&str, &str)] = &[
    ("In-person speakers", "Говорящие в комнате"),
    ("Tell the people around one microphone apart by voice when an in-person meeting ends, as Speaker 1, Speaker 2, and so on, matched on this device", "После очной встречи различает по голосу людей вокруг одного микрофона как Говорящий 1, Говорящий 2 и так далее на этом устройстве"),
];

#[rustfmt::skip]
pub(super) const HUNGARIAN: &[(&str, &str)] = &[
    ("In-person speakers", "Személyesen jelen lévő beszélők"),
    ("Tell the people around one microphone apart by voice when an in-person meeting ends, as Speaker 1, Speaker 2, and so on, matched on this device", "Személyes megbeszélés végén hang alapján megkülönbözteti az egy mikrofon körül ülőket mint 1. beszélő, 2. beszélő és így tovább, ezen az eszközön"),
];

#[rustfmt::skip]
pub(super) const TURKISH: &[(&str, &str)] = &[
    ("In-person speakers", "Yüz yüze konuşmacılar"),
    ("Tell the people around one microphone apart by voice when an in-person meeting ends, as Speaker 1, Speaker 2, and so on, matched on this device", "Yüz yüze bir toplantı bittiğinde aynı mikrofonun çevresindeki kişileri bu cihazda seslerine göre Konuşmacı 1, Konuşmacı 2 şeklinde ayırt eder"),
];

#[rustfmt::skip]
pub(super) const ITALIAN: &[(&str, &str)] = &[
    ("In-person speakers", "Interlocutori in presenza"),
    ("Tell the people around one microphone apart by voice when an in-person meeting ends, as Speaker 1, Speaker 2, and so on, matched on this device", "Al termine di una riunione in presenza distingue per voce le persone attorno a un microfono come Interlocutore 1, Interlocutore 2 e così via, su questo dispositivo"),
];

#[rustfmt::skip]
pub(super) const DUTCH: &[(&str, &str)] = &[
    ("In-person speakers", "Sprekers ter plaatse"),
    ("Tell the people around one microphone apart by voice when an in-person meeting ends, as Speaker 1, Speaker 2, and so on, matched on this device", "Onderscheid na een fysieke vergadering de mensen rond één microfoon op stem als Spreker 1, Spreker 2 enzovoort, herkend op dit apparaat"),
];
