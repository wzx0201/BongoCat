"""Add the Desk Pal keys to every catalog.

The i18n coverage test is bidirectional: a key the source names must exist in
every locale, and a key in a locale must be named by some source. That means this
script and the Rust call sites have to land together — which is why both are in
the same change.
"""

import json
import pathlib

LOCALES = pathlib.Path(__file__).resolve().parents[1] / "crates/bongocat-i18n/locales"

# One entry per language. The status/body/action strings are written to read as
# one sentence with the sentence above them: status is a short label, body
# explains the state, action is a verb.
COPY = {
    "en-US": {
        "nav": "Desk Pal",
        "title": "Let your desk pal turn typing into fish food",
        "description": "It counts keystrokes, clicks and gamepad presses, and nothing else. No key names, no text, no window titles, and nothing leaves this machine.",
        "totals": "Collected so far",
        "status": {
            "allowed": "On",
            "system_missing": "Waiting for system permission",
            "awaiting": "Not decided yet",
            "declined": "Off",
            "revoked": "Turned off by you",
        },
        "body": {
            "allowed": "Your desk pal is collecting fish food while you work. Turn this off at any time; what it already collected stays.",
            "system_missing": "This system has not granted input access yet, so nothing can be counted. Grant it in the system settings, then come back.",
            "awaiting": "Decide whether your desk pal may count your keystrokes and clicks. Nothing is counted until you say yes.",
            "declined": "Your desk pal is not counting anything. You can turn it on whenever you like.",
            "revoked": "You turned this off. Nothing is being counted, and what was already collected is still here.",
        },
        "action": {
            "accept": "Turn on",
            "decline": "Not now",
            "revoke": "Turn off",
            "open_system_settings": "Open system settings",
        },
    },
    "zh-CN": {
        "nav": "工位搭子",
        "title": "让桌宠把你的敲键盘变成鱼干",
        "description": "只统计按键次数、点击次数和手柄按键次数，仅此而已。不记录按了哪个键、不打字内容、不读窗口标题，数据不离开这台电脑。",
        "totals": "已积累",
        "status": {
            "allowed": "已开启",
            "system_missing": "等待系统授权",
            "awaiting": "还没决定",
            "declined": "已关闭",
            "revoked": "你已关闭",
        },
        "body": {
            "allowed": "你工作的时候，桌宠正在攒鱼干。随时可以关掉；已经攒下的会留着。",
            "system_missing": "系统还没授予输入访问权限，所以什么都统计不到。请到系统设置里授权，然后回来。",
            "awaiting": "决定一下：桌宠可以统计你的按键和点击吗？你同意之前，什么都不会统计。",
            "declined": "桌宠目前什么都不统计。想开启随时都可以。",
            "revoked": "你把它关掉了。现在什么都不统计，之前攒下的还在。",
        },
        "action": {
            "accept": "开启",
            "decline": "以后再说",
            "revoke": "关闭",
            "open_system_settings": "打开系统设置",
        },
    },
    "zh-TW": {
        "nav": "工位夥伴",
        "title": "讓桌寵把你的敲鍵盤變成魚乾",
        "description": "只統計按鍵次數、點擊次數和手把按鍵次數，僅此而已。不記錄按了哪個鍵、不打字內容、不讀視窗標題，資料不離開這台電腦。",
        "totals": "已累積",
        "status": {
            "allowed": "已開啟",
            "system_missing": "等待系統授權",
            "awaiting": "還沒決定",
            "declined": "已關閉",
            "revoked": "你已關閉",
        },
        "body": {
            "allowed": "你工作的時候，桌寵正在累積魚乾。隨時可以關掉；已經累積的會留著。",
            "system_missing": "系統還沒授予輸入存取權限，所以什麼都統計不到。請到系統設定裡授權，然後回來。",
            "awaiting": "決定一下：桌寵可以統計你的按鍵和點擊嗎？你同意之前，什麼都不會統計。",
            "declined": "桌寵目前什麼都不統計。想開啟隨時都可以。",
            "revoked": "你把它關掉了。現在什麼都不統計，之前累積的還在。",
        },
        "action": {
            "accept": "開啟",
            "decline": "以後再說",
            "revoke": "關閉",
            "open_system_settings": "開啟系統設定",
        },
    },
    "fr-FR": {
        "nav": "Compagnon de bureau",
        "title": "Laissez votre compagnon transformer vos frappes en nourriture",
        "description": "Il compte les frappes, les clics et les boutons de manette, rien d'autre. Aucun nom de touche, aucun texte, aucun titre de fenêtre, et rien ne quitte cet ordinateur.",
        "totals": "Déjà récolté",
        "status": {
            "allowed": "Activé",
            "system_missing": "En attente de l'autorisation système",
            "awaiting": "Pas encore décidé",
            "declined": "Désactivé",
            "revoked": "Désactivé par vous",
        },
        "body": {
            "allowed": "Votre compagnon récolte de la nourriture pendant que vous travaillez. Vous pouvez désactiver à tout moment ; ce qui est déjà récolté reste.",
            "system_missing": "Ce système n'a pas encore accordé l'accès aux entrées, donc rien ne peut être compté. Accordez-le dans les réglages du système, puis revenez.",
            "awaiting": "Décidez si votre compagnon peut compter vos frappes et vos clics. Rien n'est compté avant votre accord.",
            "declined": "Votre compagnon ne compte rien. Vous pouvez l'activer quand vous voulez.",
            "revoked": "Vous avez désactivé ceci. Rien n'est compté, et ce qui était déjà récolté est toujours là.",
        },
        "action": {
            "accept": "Activer",
            "decline": "Plus tard",
            "revoke": "Désactiver",
            "open_system_settings": "Ouvrir les réglages système",
        },
    },
    "pt-BR": {
        "nav": "Companheiro de mesa",
        "title": "Deixe seu companheiro transformar digitação em comida",
        "description": "Ele conta teclas, cliques e botões do controle, e nada mais. Sem nomes de teclas, sem texto, sem títulos de janela, e nada sai deste computador.",
        "totals": "Já coletado",
        "status": {
            "allowed": "Ativado",
            "system_missing": "Aguardando permissão do sistema",
            "awaiting": "Ainda não decidido",
            "declined": "Desativado",
            "revoked": "Desativado por você",
        },
        "body": {
            "allowed": "Seu companheiro está coletando comida enquanto você trabalha. Desative quando quiser; o que já foi coletado fica.",
            "system_missing": "Este sistema ainda não concedeu acesso à entrada, então nada pode ser contado. Conceda nas configurações do sistema e volte.",
            "awaiting": "Decida se seu companheiro pode contar suas teclas e cliques. Nada é contado até você permitir.",
            "declined": "Seu companheiro não está contando nada. Você pode ativar quando quiser.",
            "revoked": "Você desativou isto. Nada está sendo contado, e o que já foi coletado continua aqui.",
        },
        "action": {
            "accept": "Ativar",
            "decline": "Agora não",
            "revoke": "Desativar",
            "open_system_settings": "Abrir configurações do sistema",
        },
    },
    "ko-KR": {
        "nav": "책상 친구",
        "title": "책상 친구가 키보드 입력을 먹이로 바꾸게 하세요",
        "description": "키 입력 횟수, 클릭 횟수, 게임패드 버튼 횟수만 셉니다. 어떤 키인지, 무슨 글자인지, 창 제목은 읽지 않으며 데이터는 이 컴퓨터를 떠나지 않습니다.",
        "totals": "지금까지 모은 양",
        "status": {
            "allowed": "켜짐",
            "system_missing": "시스템 권한 대기 중",
            "awaiting": "아직 결정하지 않음",
            "declined": "꺼짐",
            "revoked": "직접 껐음",
        },
        "body": {
            "allowed": "작업하는 동안 책상 친구가 먹이를 모으고 있습니다. 언제든 끌 수 있고, 이미 모은 것은 그대로 남습니다.",
            "system_missing": "이 시스템이 아직 입력 접근을 허용하지 않아 아무것도 셀 수 없습니다. 시스템 설정에서 허용한 뒤 돌아오세요.",
            "awaiting": "책상 친구가 키 입력과 클릭을 셀 수 있는지 정해 주세요. 허용하기 전에는 아무것도 세지 않습니다.",
            "declined": "책상 친구는 아무것도 세지 않고 있습니다. 원할 때 언제든 켤 수 있습니다.",
            "revoked": "직접 껐습니다. 지금은 아무것도 세지 않고, 이미 모은 것은 그대로 있습니다.",
        },
        "action": {
            "accept": "켜기",
            "decline": "나중에",
            "revoke": "끄기",
            "open_system_settings": "시스템 설정 열기",
        },
    },
    "ru-RU": {
        "nav": "Настольный питомец",
        "title": "Пусть питомец превращает ваши нажатия в корм",
        "description": "Он считает нажатия клавиш, клики и кнопки геймпада — и больше ничего. Без названий клавиш, без текста, без заголовков окон, и данные не покидают этот компьютер.",
        "totals": "Уже собрано",
        "status": {
            "allowed": "Включено",
            "system_missing": "Ожидание разрешения системы",
            "awaiting": "Ещё не решено",
            "declined": "Выключено",
            "revoked": "Отключено вами",
        },
        "body": {
            "allowed": "Пока вы работаете, питомец собирает корм. Можно выключить в любой момент; собранное останется.",
            "system_missing": "Система ещё не дала доступ к вводу, поэтому считать нечего. Разрешите его в настройках системы и вернитесь.",
            "awaiting": "Решите, может ли питомец считать ваши нажатия и клики. До согласия ничего не считается.",
            "declined": "Питомец ничего не считает. Включить можно в любой момент.",
            "revoked": "Вы это отключили. Сейчас ничего не считается, а собранное осталось.",
        },
        "action": {
            "accept": "Включить",
            "decline": "Не сейчас",
            "revoke": "Выключить",
            "open_system_settings": "Открыть настройки системы",
        },
    },
    "vi-VN": {
        "nav": "Bạn nhỏ bàn làm việc",
        "title": "Để bạn nhỏ biến việc gõ phím thành thức ăn",
        "description": "Nó chỉ đếm số lần gõ phím, số lần nhấp chuột và số lần bấm tay cầm, không gì khác. Không ghi tên phím, không ghi nội dung gõ, không đọc tiêu đề cửa sổ, và dữ liệu không rời khỏi máy này.",
        "totals": "Đã tích luỹ",
        "status": {
            "allowed": "Đang bật",
            "system_missing": "Đang chờ quyền hệ thống",
            "awaiting": "Chưa quyết định",
            "declined": "Đang tắt",
            "revoked": "Bạn đã tắt",
        },
        "body": {
            "allowed": "Bạn nhỏ đang tích thức ăn trong lúc bạn làm việc. Có thể tắt bất cứ lúc nào; phần đã tích vẫn được giữ.",
            "system_missing": "Hệ thống chưa cấp quyền truy cập nhập liệu nên chưa đếm được gì. Hãy cấp quyền trong cài đặt hệ thống rồi quay lại.",
            "awaiting": "Hãy quyết định xem bạn nhỏ có được đếm số lần gõ phím và nhấp chuột không. Chưa có gì được đếm cho đến khi bạn đồng ý.",
            "declined": "Bạn nhỏ hiện không đếm gì cả. Bạn có thể bật lại bất cứ lúc nào.",
            "revoked": "Bạn đã tắt mục này. Hiện không đếm gì, và phần đã tích vẫn còn.",
        },
        "action": {
            "accept": "Bật",
            "decline": "Để sau",
            "revoke": "Tắt",
            "open_system_settings": "Mở cài đặt hệ thống",
        },
    },
    "ar-SA": {
        "nav": "رفيق المكتب",
        "title": "دع رفيق مكتبك يحوّل كتابتك إلى طعام",
        "description": "يعدّ ضغطات المفاتيح والنقرات وأزرار ذراع التحكم فقط، ولا شيء غير ذلك. بلا أسماء مفاتيح، وبلا نصوص، وبلا عناوين نوافذ، ولا تغادر البيانات هذا الجهاز.",
        "totals": "ما جُمع حتى الآن",
        "status": {
            "allowed": "مُفعّل",
            "system_missing": "بانتظار إذن النظام",
            "awaiting": "لم يُحسم بعد",
            "declined": "مُعطّل",
            "revoked": "عطّلته بنفسك",
        },
        "body": {
            "allowed": "رفيق مكتبك يجمع الطعام أثناء عملك. يمكنك تعطيله في أي وقت؛ وما جُمع يبقى.",
            "system_missing": "لم يمنح هذا النظام إذن الوصول إلى الإدخال بعد، لذا لا يمكن عدّ أي شيء. امنحه الإذن من إعدادات النظام ثم عُد.",
            "awaiting": "قرّر ما إذا كان يحق لرفيق مكتبك عدّ ضغطاتك ونقراتك. لن يُعدّ شيء قبل موافقتك.",
            "declined": "رفيق مكتبك لا يعدّ أي شيء. يمكنك تفعيله وقتما تشاء.",
            "revoked": "لقد عطّلت هذا. لا يُعدّ شيء الآن، وما جُمع سابقًا ما زال محفوظًا.",
        },
        "action": {
            "accept": "تفعيل",
            "decline": "ليس الآن",
            "revoke": "تعطيل",
            "open_system_settings": "فتح إعدادات النظام",
        },
    },
}


def main() -> None:
    written = 0
    for locale, copy in COPY.items():
        path = LOCALES / f"{locale}.json"
        document = json.loads(path.read_text(encoding="utf-8"))

        navigation = document.setdefault("navigation", {})
        navigation["deskpal"] = {"title": copy["nav"]}

        document["deskpal"] = {
            "consent": {
                "title": copy["title"],
                "description": copy["description"],
                "totals": {"title": copy["totals"]},
                "status": copy["status"],
                "body": copy["body"],
                "action": copy["action"],
            }
        }

        path.write_text(
            json.dumps(document, ensure_ascii=False, indent=2) + "\n",
            encoding="utf-8",
        )
        written += 1
        print(f"{locale}: deskpal keys added")

    print(f"locales written: {written}")


if __name__ == "__main__":
    main()
