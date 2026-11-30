# Bash completion for freedas

__freedas_match() {
    local cur="$1"
    shift
    COMPREPLY=()
    local cand
    for cand in "$@"; do
        case "$cand" in
            "$cur"*) COMPREPLY+=("$cand") ;;
        esac
    done
}

__freedas_match_eq() {
    local prefix="$1"
    local val_cur="$2"
    shift 2
    COMPREPLY=()
    local cand
    for cand in "$@"; do
        case "$cand" in
            "$val_cur"*) COMPREPLY+=("${prefix}=${cand}") ;;
        esac
    done
}

__freedas_complete() {
    local cur="${COMP_WORDS[COMP_CWORD]}"
    local node=0
    local i=1
    local after_double_dash=0
    local active_flag=""

    while [ "$i" -lt "$COMP_CWORD" ]; do
        local word="${COMP_WORDS[$i]}"
        if [ "$word" = "--" ]; then
            after_double_dash=1
            break
        fi

        if [ "$i" -gt 1 ] && [ "$word" = "=" ]; then
            local eq_prev="${COMP_WORDS[$((i - 1))]}"
            case "$eq_prev" in
                --*)
                    if [ $((i + 1)) -lt "$COMP_CWORD" ]; then
                        i=$((i + 2))
                        continue
                    else
                        active_flag="$eq_prev"
                        break
                    fi
                    ;;
            esac
        fi

        case "$word" in
            --*=*)
                i=$((i + 1))
                continue
                ;;
        esac

        local takes_val=0
        case "$node:$word" in
            0:'--cd'|0:'-C'|0:'--profile'|0:'-p'|0:'--config'|0:'--set'|0:'--sandbox'|0:'-s'|0:'--add-dir'|0:'--local-provider'|0:'--session'|0:'-S'|0:'--agent'|0:'--model'|0:'-m'|0:'--variant'|0:'--image'|0:'-i') takes_val=1 ;;
            1:'--format'|1:'--color'|1:'--file'|1:'-f'|1:'--image'|1:'-i'|1:'--output-schema'|1:'--output-last-message'|1:'-o'|1:'--attach'|1:'--title'|1:'--session'|1:'-S'|1:'--agent'|1:'--model'|1:'-m'|1:'--variant'|1:'--cd'|1:'-C'|1:'--profile'|1:'-p'|1:'--config'|1:'--set'|1:'--sandbox'|1:'-s'|1:'--add-dir'|1:'--local-provider') takes_val=1 ;;
            2:'--format'|2:'--color'|2:'--image'|2:'-i'|2:'--output-schema'|2:'--output-last-message'|2:'-o'|2:'--title'|2:'--agent'|2:'--model'|2:'-m'|2:'--variant'|2:'--cd'|2:'-C'|2:'--profile'|2:'-p'|2:'--config'|2:'--set'|2:'--sandbox'|2:'-s'|2:'--add-dir'|2:'--local-provider') takes_val=1 ;;
            3:'--format'|3:'--color'|3:'--image'|3:'-i'|3:'--output-schema'|3:'--output-last-message'|3:'-o'|3:'--title'|3:'--agent'|3:'--model'|3:'-m'|3:'--variant'|3:'--cd'|3:'-C'|3:'--profile'|3:'-p'|3:'--config'|3:'--set'|3:'--sandbox'|3:'-s'|3:'--add-dir'|3:'--local-provider') takes_val=1 ;;
            4:'--base'|4:'--commit'|4:'--title'|4:'--format'|4:'--color'|4:'--image'|4:'-i'|4:'--output-schema'|4:'--output-last-message'|4:'-o'|4:'--agent'|4:'--model'|4:'-m'|4:'--variant'|4:'--cd'|4:'-C'|4:'--profile'|4:'-p'|4:'--config'|4:'--set'|4:'--sandbox'|4:'-s'|4:'--add-dir'|4:'--local-provider') takes_val=1 ;;
            10:'--base'|10:'--commit'|10:'--title'|10:'--format'|10:'--color'|10:'--output-last-message'|10:'-o'|10:'--model'|10:'-m'|10:'--variant'|10:'--cd'|10:'-C'|10:'--profile'|10:'-p'|10:'--config'|10:'--set'|10:'--sandbox'|10:'-s'|10:'--add-dir'|10:'--local-provider') takes_val=1 ;;
            11:'--model'|11:'-m'|11:'--variant'|11:'--image'|11:'-i'|11:'--cd'|11:'-C'|11:'--profile'|11:'-p'|11:'--config'|11:'--set'|11:'--sandbox'|11:'-s'|11:'--add-dir'|11:'--local-provider') takes_val=1 ;;
            12:'--model'|12:'-m'|12:'--variant'|12:'--image'|12:'-i'|12:'--cd'|12:'-C'|12:'--profile'|12:'-p'|12:'--config'|12:'--set'|12:'--sandbox'|12:'-s'|12:'--add-dir'|12:'--local-provider') takes_val=1 ;;
            13:'--cd'|13:'-C'|13:'--profile'|13:'-p'|13:'--config'|13:'--set'|13:'--sandbox'|13:'-s'|13:'--add-dir'|13:'--local-provider') takes_val=1 ;;
            14:'--cd'|14:'-C'|14:'--profile'|14:'-p'|14:'--config'|14:'--set'|14:'--sandbox'|14:'-s'|14:'--add-dir'|14:'--local-provider') takes_val=1 ;;
            15:'--cd'|15:'-C'|15:'--profile'|15:'-p'|15:'--config'|15:'--set'|15:'--sandbox'|15:'-s'|15:'--add-dir'|15:'--local-provider') takes_val=1 ;;
            19:'--cd'|19:'-C'|19:'--profile'|19:'-p'|19:'--config'|19:'--set'|19:'--sandbox'|19:'-s'|19:'--add-dir'|19:'--local-provider') takes_val=1 ;;
            20:'--cd'|20:'-C'|20:'--profile'|20:'-p'|20:'--config'|20:'--set'|20:'--sandbox'|20:'-s'|20:'--add-dir'|20:'--local-provider') takes_val=1 ;;
            21:'--cd'|21:'-C'|21:'--profile'|21:'-p'|21:'--config'|21:'--set'|21:'--sandbox'|21:'-s'|21:'--add-dir'|21:'--local-provider') takes_val=1 ;;
            22:'--cd'|22:'-C'|22:'--profile'|22:'-p'|22:'--config'|22:'--set'|22:'--sandbox'|22:'-s'|22:'--add-dir'|22:'--local-provider') takes_val=1 ;;
            23:'--cd'|23:'-C'|23:'--profile'|23:'-p'|23:'--config'|23:'--set'|23:'--sandbox'|23:'-s'|23:'--add-dir'|23:'--local-provider') takes_val=1 ;;
            29:'--cd'|29:'-C'|29:'--profile'|29:'-p'|29:'--config'|29:'--set'|29:'--sandbox'|29:'-s'|29:'--add-dir'|29:'--local-provider') takes_val=1 ;;
            30:'--cd'|30:'-C'|30:'--profile'|30:'-p'|30:'--config'|30:'--set'|30:'--sandbox'|30:'-s'|30:'--add-dir'|30:'--local-provider') takes_val=1 ;;
            31:'--cd'|31:'-C'|31:'--profile'|31:'-p'|31:'--config'|31:'--set'|31:'--sandbox'|31:'-s'|31:'--add-dir'|31:'--local-provider') takes_val=1 ;;
            32:'--cd'|32:'-C'|32:'--profile'|32:'-p'|32:'--config'|32:'--set'|32:'--sandbox'|32:'-s'|32:'--add-dir'|32:'--local-provider') takes_val=1 ;;
            33:'--mode'|33:'--network'|33:'--cd'|33:'-C'|33:'--profile'|33:'-p'|33:'--config'|33:'--set'|33:'--sandbox'|33:'-s'|33:'--add-dir'|33:'--local-provider') takes_val=1 ;;
            34:'--bin-name'|34:'--cd'|34:'-C'|34:'--profile'|34:'-p'|34:'--config'|34:'--set'|34:'--sandbox'|34:'-s'|34:'--add-dir'|34:'--local-provider') takes_val=1 ;;
            35:'--target'|35:'--cd'|35:'-C'|35:'--profile'|35:'-p'|35:'--config'|35:'--set'|35:'--sandbox'|35:'-s'|35:'--add-dir'|35:'--local-provider') takes_val=1 ;;
            36:'--cd'|36:'-C'|36:'--profile'|36:'-p'|36:'--config'|36:'--set'|36:'--sandbox'|36:'-s'|36:'--add-dir'|36:'--local-provider') takes_val=1 ;;
            37:'--rules'|37:'-r'|37:'--cd'|37:'-C'|37:'--profile'|37:'-p'|37:'--config'|37:'--set'|37:'--sandbox'|37:'-s'|37:'--add-dir'|37:'--local-provider') takes_val=1 ;;
            41:'--cd'|41:'-C'|41:'--profile'|41:'-p'|41:'--config'|41:'--set'|41:'--sandbox'|41:'-s'|41:'--add-dir'|41:'--local-provider') takes_val=1 ;;
            42:'--cd'|42:'-C'|42:'--profile'|42:'-p'|42:'--config'|42:'--set'|42:'--sandbox'|42:'-s'|42:'--add-dir'|42:'--local-provider') takes_val=1 ;;
            43:'--cd'|43:'-C'|43:'--profile'|43:'-p'|43:'--config'|43:'--set'|43:'--sandbox'|43:'-s'|43:'--add-dir'|43:'--local-provider') takes_val=1 ;;
            44:'--cd'|44:'-C'|44:'--profile'|44:'-p'|44:'--config'|44:'--set'|44:'--sandbox'|44:'-s'|44:'--add-dir'|44:'--local-provider') takes_val=1 ;;
            45:'--cd'|45:'-C'|45:'--profile'|45:'-p'|45:'--config'|45:'--set'|45:'--sandbox'|45:'-s'|45:'--add-dir'|45:'--local-provider') takes_val=1 ;;
            46:'--cd'|46:'-C'|46:'--profile'|46:'-p'|46:'--config'|46:'--set'|46:'--sandbox'|46:'-s'|46:'--add-dir'|46:'--local-provider') takes_val=1 ;;
            47:'--cd'|47:'-C'|47:'--profile'|47:'-p'|47:'--config'|47:'--set'|47:'--sandbox'|47:'-s'|47:'--add-dir'|47:'--local-provider') takes_val=1 ;;
            48:'--at'|48:'--cd'|48:'-C'|48:'--profile'|48:'-p'|48:'--config'|48:'--set'|48:'--sandbox'|48:'-s'|48:'--add-dir'|48:'--local-provider') takes_val=1 ;;
            49:'--cd'|49:'-C'|49:'--profile'|49:'-p'|49:'--config'|49:'--set'|49:'--sandbox'|49:'-s'|49:'--add-dir'|49:'--local-provider') takes_val=1 ;;
            58:'--output'|58:'--cd'|58:'-C'|58:'--profile'|58:'-p'|58:'--config'|58:'--set'|58:'--sandbox'|58:'-s'|58:'--add-dir'|58:'--local-provider') takes_val=1 ;;
            59:'--cd'|59:'-C'|59:'--profile'|59:'-p'|59:'--config'|59:'--set'|59:'--sandbox'|59:'-s'|59:'--add-dir'|59:'--local-provider') takes_val=1 ;;
            60:'--days'|60:'--project'|60:'--cd'|60:'-C'|60:'--profile'|60:'-p'|60:'--config'|60:'--set'|60:'--sandbox'|60:'-s'|60:'--add-dir'|60:'--local-provider') takes_val=1 ;;
            61:'--dir'|61:'--memory'|61:'--cd'|61:'-C'|61:'--profile'|61:'-p'|61:'--config'|61:'--set'|61:'--sandbox'|61:'-s'|61:'--add-dir'|61:'--local-provider') takes_val=1 ;;
            62:'--cd'|62:'-C'|62:'--profile'|62:'-p'|62:'--config'|62:'--set'|62:'--sandbox'|62:'-s'|62:'--add-dir'|62:'--local-provider') takes_val=1 ;;
            63:'--id'|63:'--description'|63:'--mode'|63:'--model'|63:'--permission'|63:'--cd'|63:'-C'|63:'--profile'|63:'-p'|63:'--config'|63:'--set'|63:'--sandbox'|63:'-s'|63:'--add-dir'|63:'--local-provider') takes_val=1 ;;
            64:'--cd'|64:'-C'|64:'--profile'|64:'-p'|64:'--config'|64:'--set'|64:'--sandbox'|64:'-s'|64:'--add-dir'|64:'--local-provider') takes_val=1 ;;
            69:'--cd'|69:'-C'|69:'--profile'|69:'-p'|69:'--config'|69:'--set'|69:'--sandbox'|69:'-s'|69:'--add-dir'|69:'--local-provider') takes_val=1 ;;
            70:'--cd'|70:'-C'|70:'--profile'|70:'-p'|70:'--config'|70:'--set'|70:'--sandbox'|70:'-s'|70:'--add-dir'|70:'--local-provider') takes_val=1 ;;
            71:'--dir'|71:'--cd'|71:'-C'|71:'--profile'|71:'-p'|71:'--config'|71:'--set'|71:'--sandbox'|71:'-s'|71:'--add-dir'|71:'--local-provider') takes_val=1 ;;
            72:'--cd'|72:'-C'|72:'--profile'|72:'-p'|72:'--config'|72:'--set'|72:'--sandbox'|72:'-s'|72:'--add-dir'|72:'--local-provider') takes_val=1 ;;
            73:'--cd'|73:'-C'|73:'--profile'|73:'-p'|73:'--config'|73:'--set'|73:'--sandbox'|73:'-s'|73:'--add-dir'|73:'--local-provider') takes_val=1 ;;
            80:'--cd'|80:'-C'|80:'--profile'|80:'-p'|80:'--config'|80:'--set'|80:'--sandbox'|80:'-s'|80:'--add-dir'|80:'--local-provider') takes_val=1 ;;
            81:'--cd'|81:'-C'|81:'--profile'|81:'-p'|81:'--config'|81:'--set'|81:'--sandbox'|81:'-s'|81:'--add-dir'|81:'--local-provider') takes_val=1 ;;
            82:'--cd'|82:'-C'|82:'--profile'|82:'-p'|82:'--config'|82:'--set'|82:'--sandbox'|82:'-s'|82:'--add-dir'|82:'--local-provider') takes_val=1 ;;
            83:'--url'|83:'--env'|83:'--bearer-token-env-var'|83:'--cd'|83:'-C'|83:'--profile'|83:'-p'|83:'--config'|83:'--set'|83:'--sandbox'|83:'-s'|83:'--add-dir'|83:'--local-provider') takes_val=1 ;;
            84:'--cd'|84:'-C'|84:'--profile'|84:'-p'|84:'--config'|84:'--set'|84:'--sandbox'|84:'-s'|84:'--add-dir'|84:'--local-provider') takes_val=1 ;;
            85:'--oauth-client-id'|85:'--oauth-client-secret'|85:'--scopes'|85:'--cd'|85:'-C'|85:'--profile'|85:'-p'|85:'--config'|85:'--set'|85:'--sandbox'|85:'-s'|85:'--add-dir'|85:'--local-provider') takes_val=1 ;;
            86:'--cd'|86:'-C'|86:'--profile'|86:'-p'|86:'--config'|86:'--set'|86:'--sandbox'|86:'-s'|86:'--add-dir'|86:'--local-provider') takes_val=1 ;;
            87:'--cd'|87:'-C'|87:'--profile'|87:'-p'|87:'--config'|87:'--set'|87:'--sandbox'|87:'-s'|87:'--add-dir'|87:'--local-provider') takes_val=1 ;;
            97:'--cd'|97:'-C'|97:'--profile'|97:'-p'|97:'--config'|97:'--set'|97:'--sandbox'|97:'-s'|97:'--add-dir'|97:'--local-provider') takes_val=1 ;;
            98:'--cd'|98:'-C'|98:'--profile'|98:'-p'|98:'--config'|98:'--set'|98:'--sandbox'|98:'-s'|98:'--add-dir'|98:'--local-provider') takes_val=1 ;;
            99:'--cd'|99:'-C'|99:'--profile'|99:'-p'|99:'--config'|99:'--set'|99:'--sandbox'|99:'-s'|99:'--add-dir'|99:'--local-provider') takes_val=1 ;;
            100:'--cd'|100:'-C'|100:'--profile'|100:'-p'|100:'--config'|100:'--set'|100:'--sandbox'|100:'-s'|100:'--add-dir'|100:'--local-provider') takes_val=1 ;;
            106:'--cd'|106:'-C'|106:'--profile'|106:'-p'|106:'--config'|106:'--set'|106:'--sandbox'|106:'-s'|106:'--add-dir'|106:'--local-provider') takes_val=1 ;;
            107:'--cd'|107:'-C'|107:'--profile'|107:'-p'|107:'--config'|107:'--set'|107:'--sandbox'|107:'-s'|107:'--add-dir'|107:'--local-provider') takes_val=1 ;;
            108:'--cd'|108:'-C'|108:'--profile'|108:'-p'|108:'--config'|108:'--set'|108:'--sandbox'|108:'-s'|108:'--add-dir'|108:'--local-provider') takes_val=1 ;;
            109:'--cd'|109:'-C'|109:'--profile'|109:'-p'|109:'--config'|109:'--set'|109:'--sandbox'|109:'-s'|109:'--add-dir'|109:'--local-provider') takes_val=1 ;;
            110:'--cd'|110:'-C'|110:'--profile'|110:'-p'|110:'--config'|110:'--set'|110:'--sandbox'|110:'-s'|110:'--add-dir'|110:'--local-provider') takes_val=1 ;;
            116:'--cd'|116:'-C'|116:'--profile'|116:'-p'|116:'--config'|116:'--set'|116:'--sandbox'|116:'-s'|116:'--add-dir'|116:'--local-provider') takes_val=1 ;;
            117:'--cd'|117:'-C'|117:'--profile'|117:'-p'|117:'--config'|117:'--set'|117:'--sandbox'|117:'-s'|117:'--add-dir'|117:'--local-provider') takes_val=1 ;;
            118:'--cd'|118:'-C'|118:'--profile'|118:'-p'|118:'--config'|118:'--set'|118:'--sandbox'|118:'-s'|118:'--add-dir'|118:'--local-provider') takes_val=1 ;;
            123:'--port'|123:'--cd'|123:'-C'|123:'--profile'|123:'-p'|123:'--config'|123:'--set'|123:'--sandbox'|123:'-s'|123:'--add-dir'|123:'--local-provider') takes_val=1 ;;
            124:'--port'|124:'--hostname'|124:'--cors'|124:'--cd'|124:'-C'|124:'--profile'|124:'-p'|124:'--config'|124:'--set'|124:'--sandbox'|124:'-s'|124:'--add-dir'|124:'--local-provider') takes_val=1 ;;
            125:'--cd'|125:'-C'|125:'--profile'|125:'-p'|125:'--config'|125:'--set'|125:'--sandbox'|125:'-s'|125:'--add-dir'|125:'--local-provider') takes_val=1 ;;
            126:'--cd'|126:'-C'|126:'--profile'|126:'-p'|126:'--config'|126:'--set'|126:'--sandbox'|126:'-s'|126:'--add-dir'|126:'--local-provider') takes_val=1 ;;
            127:'--cd'|127:'-C'|127:'--profile'|127:'-p'|127:'--config'|127:'--set'|127:'--sandbox'|127:'-s'|127:'--add-dir'|127:'--local-provider') takes_val=1 ;;
            128:'--cd'|128:'-C'|128:'--profile'|128:'-p'|128:'--config'|128:'--set'|128:'--sandbox'|128:'-s'|128:'--add-dir'|128:'--local-provider') takes_val=1 ;;
            129:'--cd'|129:'-C'|129:'--profile'|129:'-p'|129:'--config'|129:'--set'|129:'--sandbox'|129:'-s'|129:'--add-dir'|129:'--local-provider') takes_val=1 ;;
            130:'--cd'|130:'-C'|130:'--profile'|130:'-p'|130:'--config'|130:'--set'|130:'--sandbox'|130:'-s'|130:'--add-dir'|130:'--local-provider') takes_val=1 ;;
            131:'--cd'|131:'-C'|131:'--profile'|131:'-p'|131:'--config'|131:'--set'|131:'--sandbox'|131:'-s'|131:'--add-dir'|131:'--local-provider') takes_val=1 ;;
            139:'--cd'|139:'-C'|139:'--profile'|139:'-p'|139:'--config'|139:'--set'|139:'--sandbox'|139:'-s'|139:'--add-dir'|139:'--local-provider') takes_val=1 ;;
            140:'--cd'|140:'-C'|140:'--profile'|140:'-p'|140:'--config'|140:'--set'|140:'--sandbox'|140:'-s'|140:'--add-dir'|140:'--local-provider') takes_val=1 ;;
            141:'--cd'|141:'-C'|141:'--profile'|141:'-p'|141:'--config'|141:'--set'|141:'--sandbox'|141:'-s'|141:'--add-dir'|141:'--local-provider') takes_val=1 ;;
            146:'--cd'|146:'-C'|146:'--profile'|146:'-p'|146:'--config'|146:'--set'|146:'--sandbox'|146:'-s'|146:'--add-dir'|146:'--local-provider') takes_val=1 ;;
            147:'--cd'|147:'-C'|147:'--profile'|147:'-p'|147:'--config'|147:'--set'|147:'--sandbox'|147:'-s'|147:'--add-dir'|147:'--local-provider') takes_val=1 ;;
            148:'--cd'|148:'-C'|148:'--profile'|148:'-p'|148:'--config'|148:'--set'|148:'--sandbox'|148:'-s'|148:'--add-dir'|148:'--local-provider') takes_val=1 ;;
            149:'--cd'|149:'-C'|149:'--profile'|149:'-p'|149:'--config'|149:'--set'|149:'--sandbox'|149:'-s'|149:'--add-dir'|149:'--local-provider') takes_val=1 ;;
            150:'--cd'|150:'-C'|150:'--profile'|150:'-p'|150:'--config'|150:'--set'|150:'--sandbox'|150:'-s'|150:'--add-dir'|150:'--local-provider') takes_val=1 ;;
            157:'--cd'|157:'-C'|157:'--profile'|157:'-p'|157:'--config'|157:'--set'|157:'--sandbox'|157:'-s'|157:'--add-dir'|157:'--local-provider') takes_val=1 ;;
            158:'--cd'|158:'-C'|158:'--profile'|158:'-p'|158:'--config'|158:'--set'|158:'--sandbox'|158:'-s'|158:'--add-dir'|158:'--local-provider') takes_val=1 ;;
            159:'--suite'|159:'--repeat'|159:'--router'|159:'--model'|159:'--cd'|159:'-C'|159:'--profile'|159:'-p'|159:'--config'|159:'--set'|159:'--sandbox'|159:'-s'|159:'--add-dir'|159:'--local-provider') takes_val=1 ;;
            163:'--cd'|163:'-C'|163:'--profile'|163:'-p'|163:'--config'|163:'--set'|163:'--sandbox'|163:'-s'|163:'--add-dir'|163:'--local-provider') takes_val=1 ;;
            164:'--cd'|164:'-C'|164:'--profile'|164:'-p'|164:'--config'|164:'--set'|164:'--sandbox'|164:'-s'|164:'--add-dir'|164:'--local-provider') takes_val=1 ;;
            165:'--cd'|165:'-C'|165:'--profile'|165:'-p'|165:'--config'|165:'--set'|165:'--sandbox'|165:'-s'|165:'--add-dir'|165:'--local-provider') takes_val=1 ;;
        esac
        if [ "$takes_val" -eq 1 ]; then
            if [ $((i + 1)) -lt "$COMP_CWORD" ]; then
                if [ "${COMP_WORDS[$((i + 1))]}" = "=" ]; then
                    if [ $((i + 2)) -lt "$COMP_CWORD" ]; then
                        i=$((i + 3))
                        continue
                    else
                        active_flag="$word"
                        break
                    fi
                fi
                i=$((i + 2))
                continue
            else
                active_flag="$word"
                break
            fi
        fi

        case "$word" in
            -*)
                i=$((i + 1))
                continue
                ;;
        esac

        case "$node:$word" in
            0:'run'|0:'exec'|0:'e') node=1 ;;
            0:'review') node=10 ;;
            0:'resume') node=11 ;;
            0:'fork') node=12 ;;
            0:'apply'|0:'a') node=13 ;;
            0:'login') node=14 ;;
            0:'logout') node=19 ;;
            0:'features') node=20 ;;
            0:'archive') node=29 ;;
            0:'unarchive') node=30 ;;
            0:'delete') node=31 ;;
            0:'doctor') node=32 ;;
            0:'sandbox') node=33 ;;
            0:'completion') node=34 ;;
            0:'hooks') node=35 ;;
            0:'execpolicy') node=36 ;;
            0:'attach') node=41 ;;
            0:'pr') node=42 ;;
            0:'session') node=43 ;;
            0:'export') node=58 ;;
            0:'import') node=59 ;;
            0:'stats') node=60 ;;
            0:'sync') node=61 ;;
            0:'agent') node=62 ;;
            0:'skill') node=69 ;;
            0:'mcp') node=80 ;;
            0:'plugin') node=97 ;;
            0:'models') node=106 ;;
            0:'providers') node=107 ;;
            0:'workspace') node=116 ;;
            0:'web') node=123 ;;
            0:'serve') node=124 ;;
            0:'acp') node=125 ;;
            0:'relay') node=126 ;;
            0:'router') node=139 ;;
            0:'memory') node=146 ;;
            0:'rules') node=157 ;;
            0:'bench') node=158 ;;
            0:'debug') node=163 ;;
            0:'upgrade') node=164 ;;
            0:'uninstall') node=165 ;;
            0:'help') node=166 ;;
            1:'resume') node=2 ;;
            1:'fork') node=3 ;;
            1:'review') node=4 ;;
            1:'help') node=5 ;;
            5:'resume') node=6 ;;
            5:'fork') node=7 ;;
            5:'review') node=8 ;;
            5:'help') node=9 ;;
            14:'status') node=15 ;;
            14:'help') node=16 ;;
            16:'status') node=17 ;;
            16:'help') node=18 ;;
            20:'list') node=21 ;;
            20:'enable') node=22 ;;
            20:'disable') node=23 ;;
            20:'help') node=24 ;;
            24:'list') node=25 ;;
            24:'enable') node=26 ;;
            24:'disable') node=27 ;;
            24:'help') node=28 ;;
            36:'check') node=37 ;;
            36:'help') node=38 ;;
            38:'check') node=39 ;;
            38:'help') node=40 ;;
            43:'list') node=44 ;;
            43:'delete') node=45 ;;
            43:'archive') node=46 ;;
            43:'unarchive') node=47 ;;
            43:'fork') node=48 ;;
            43:'rename') node=49 ;;
            43:'help') node=50 ;;
            50:'list') node=51 ;;
            50:'delete') node=52 ;;
            50:'archive') node=53 ;;
            50:'unarchive') node=54 ;;
            50:'fork') node=55 ;;
            50:'rename') node=56 ;;
            50:'help') node=57 ;;
            62:'create') node=63 ;;
            62:'list') node=64 ;;
            62:'help') node=65 ;;
            65:'create') node=66 ;;
            65:'list') node=67 ;;
            65:'help') node=68 ;;
            69:'list') node=70 ;;
            69:'push') node=71 ;;
            69:'pull') node=72 ;;
            69:'forget') node=73 ;;
            69:'help') node=74 ;;
            74:'list') node=75 ;;
            74:'push') node=76 ;;
            74:'pull') node=77 ;;
            74:'forget') node=78 ;;
            74:'help') node=79 ;;
            80:'list') node=81 ;;
            80:'get') node=82 ;;
            80:'add') node=83 ;;
            80:'remove') node=84 ;;
            80:'auth'|80:'login') node=85 ;;
            80:'logout') node=86 ;;
            80:'debug') node=87 ;;
            80:'help') node=88 ;;
            88:'list') node=89 ;;
            88:'get') node=90 ;;
            88:'add') node=91 ;;
            88:'remove') node=92 ;;
            88:'auth') node=93 ;;
            88:'logout') node=94 ;;
            88:'debug') node=95 ;;
            88:'help') node=96 ;;
            97:'list') node=98 ;;
            97:'remove') node=99 ;;
            97:'update') node=100 ;;
            97:'help') node=101 ;;
            101:'list') node=102 ;;
            101:'remove') node=103 ;;
            101:'update') node=104 ;;
            101:'help') node=105 ;;
            107:'login') node=108 ;;
            107:'list') node=109 ;;
            107:'logout') node=110 ;;
            107:'help') node=111 ;;
            111:'login') node=112 ;;
            111:'list') node=113 ;;
            111:'logout') node=114 ;;
            111:'help') node=115 ;;
            116:'list') node=117 ;;
            116:'use') node=118 ;;
            116:'help') node=119 ;;
            119:'list') node=120 ;;
            119:'use') node=121 ;;
            119:'help') node=122 ;;
            126:'start') node=127 ;;
            126:'stop') node=128 ;;
            126:'share') node=129 ;;
            126:'unshare') node=130 ;;
            126:'status') node=131 ;;
            126:'help') node=132 ;;
            132:'start') node=133 ;;
            132:'stop') node=134 ;;
            132:'share') node=135 ;;
            132:'unshare') node=136 ;;
            132:'status') node=137 ;;
            132:'help') node=138 ;;
            139:'explain') node=140 ;;
            139:'stats') node=141 ;;
            139:'help') node=142 ;;
            142:'explain') node=143 ;;
            142:'stats') node=144 ;;
            142:'help') node=145 ;;
            146:'list') node=147 ;;
            146:'show') node=148 ;;
            146:'forget') node=149 ;;
            146:'export') node=150 ;;
            146:'help') node=151 ;;
            151:'list') node=152 ;;
            151:'show') node=153 ;;
            151:'forget') node=154 ;;
            151:'export') node=155 ;;
            151:'help') node=156 ;;
            158:'run') node=159 ;;
            158:'help') node=160 ;;
            160:'run') node=161 ;;
            160:'help') node=162 ;;
            166:'run') node=167 ;;
            166:'review') node=171 ;;
            166:'resume') node=172 ;;
            166:'fork') node=173 ;;
            166:'apply') node=174 ;;
            166:'login') node=175 ;;
            166:'logout') node=177 ;;
            166:'features') node=178 ;;
            166:'archive') node=182 ;;
            166:'unarchive') node=183 ;;
            166:'delete') node=184 ;;
            166:'doctor') node=185 ;;
            166:'sandbox') node=186 ;;
            166:'completion') node=187 ;;
            166:'hooks') node=188 ;;
            166:'execpolicy') node=189 ;;
            166:'attach') node=191 ;;
            166:'pr') node=192 ;;
            166:'session') node=193 ;;
            166:'export') node=200 ;;
            166:'import') node=201 ;;
            166:'stats') node=202 ;;
            166:'sync') node=203 ;;
            166:'agent') node=204 ;;
            166:'skill') node=207 ;;
            166:'mcp') node=212 ;;
            166:'plugin') node=220 ;;
            166:'models') node=224 ;;
            166:'providers') node=225 ;;
            166:'workspace') node=229 ;;
            166:'web') node=232 ;;
            166:'serve') node=233 ;;
            166:'acp') node=234 ;;
            166:'relay') node=235 ;;
            166:'router') node=241 ;;
            166:'memory') node=244 ;;
            166:'rules') node=249 ;;
            166:'bench') node=250 ;;
            166:'debug') node=252 ;;
            166:'upgrade') node=253 ;;
            166:'uninstall') node=254 ;;
            166:'help') node=255 ;;
            167:'resume') node=168 ;;
            167:'fork') node=169 ;;
            167:'review') node=170 ;;
            175:'status') node=176 ;;
            178:'list') node=179 ;;
            178:'enable') node=180 ;;
            178:'disable') node=181 ;;
            189:'check') node=190 ;;
            193:'list') node=194 ;;
            193:'delete') node=195 ;;
            193:'archive') node=196 ;;
            193:'unarchive') node=197 ;;
            193:'fork') node=198 ;;
            193:'rename') node=199 ;;
            204:'create') node=205 ;;
            204:'list') node=206 ;;
            207:'list') node=208 ;;
            207:'push') node=209 ;;
            207:'pull') node=210 ;;
            207:'forget') node=211 ;;
            212:'list') node=213 ;;
            212:'get') node=214 ;;
            212:'add') node=215 ;;
            212:'remove') node=216 ;;
            212:'auth') node=217 ;;
            212:'logout') node=218 ;;
            212:'debug') node=219 ;;
            220:'list') node=221 ;;
            220:'remove') node=222 ;;
            220:'update') node=223 ;;
            225:'login') node=226 ;;
            225:'list') node=227 ;;
            225:'logout') node=228 ;;
            229:'list') node=230 ;;
            229:'use') node=231 ;;
            235:'start') node=236 ;;
            235:'stop') node=237 ;;
            235:'share') node=238 ;;
            235:'unshare') node=239 ;;
            235:'status') node=240 ;;
            241:'explain') node=242 ;;
            241:'stats') node=243 ;;
            244:'list') node=245 ;;
            244:'show') node=246 ;;
            244:'forget') node=247 ;;
            244:'export') node=248 ;;
            250:'run') node=251 ;;
        esac
        i=$((i + 1))
    done

    COMPREPLY=()
    if [ "$after_double_dash" -eq 1 ]; then
        compopt -o default 2>/dev/null || true
        return 0
    fi

    if [ -n "$active_flag" ]; then
        case "$node:$active_flag" in
            0:'--sandbox'|0:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            0:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            0:'--session'|0:'-S') return 0 ;;
            0:'--worktree') return 0 ;;
            0:'--agent') return 0 ;;
            0:'--model'|0:'-m') return 0 ;;
            0:'--variant') return 0 ;;
            1:'--format') __freedas_match "$cur" 'json' 'text'; return 0 ;;
            1:'--color') __freedas_match "$cur" 'auto' 'always' 'never'; return 0 ;;
            1:'--attach') return 0 ;;
            1:'--title') return 0 ;;
            1:'--worktree') return 0 ;;
            1:'--session'|1:'-S') return 0 ;;
            1:'--agent') return 0 ;;
            1:'--model'|1:'-m') return 0 ;;
            1:'--variant') return 0 ;;
            1:'--sandbox'|1:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            1:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            2:'--format') __freedas_match "$cur" 'json' 'text'; return 0 ;;
            2:'--color') __freedas_match "$cur" 'auto' 'always' 'never'; return 0 ;;
            2:'--title') return 0 ;;
            2:'--worktree') return 0 ;;
            2:'--agent') return 0 ;;
            2:'--model'|2:'-m') return 0 ;;
            2:'--variant') return 0 ;;
            2:'--sandbox'|2:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            2:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            3:'--format') __freedas_match "$cur" 'json' 'text'; return 0 ;;
            3:'--color') __freedas_match "$cur" 'auto' 'always' 'never'; return 0 ;;
            3:'--title') return 0 ;;
            3:'--worktree') return 0 ;;
            3:'--agent') return 0 ;;
            3:'--model'|3:'-m') return 0 ;;
            3:'--variant') return 0 ;;
            3:'--sandbox'|3:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            3:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            4:'--title') return 0 ;;
            4:'--format') __freedas_match "$cur" 'json' 'text'; return 0 ;;
            4:'--color') __freedas_match "$cur" 'auto' 'always' 'never'; return 0 ;;
            4:'--worktree') return 0 ;;
            4:'--agent') return 0 ;;
            4:'--model'|4:'-m') return 0 ;;
            4:'--variant') return 0 ;;
            4:'--sandbox'|4:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            4:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            10:'--title') return 0 ;;
            10:'--format') __freedas_match "$cur" 'json' 'text'; return 0 ;;
            10:'--color') __freedas_match "$cur" 'auto' 'always' 'never'; return 0 ;;
            10:'--model'|10:'-m') return 0 ;;
            10:'--variant') return 0 ;;
            10:'--sandbox'|10:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            10:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            11:'--model'|11:'-m') return 0 ;;
            11:'--variant') return 0 ;;
            11:'--sandbox'|11:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            11:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            12:'--model'|12:'-m') return 0 ;;
            12:'--variant') return 0 ;;
            12:'--sandbox'|12:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            12:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            13:'--sandbox'|13:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            13:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            14:'--sandbox'|14:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            14:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            15:'--sandbox'|15:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            15:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            19:'--sandbox'|19:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            19:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            20:'--sandbox'|20:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            20:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            21:'--sandbox'|21:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            21:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            22:'--sandbox'|22:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            22:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            23:'--sandbox'|23:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            23:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            29:'--sandbox'|29:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            29:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            30:'--sandbox'|30:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            30:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            31:'--sandbox'|31:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            31:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            32:'--sandbox'|32:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            32:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            33:'--sandbox'|33:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            33:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            34:'--sandbox'|34:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            34:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            35:'--sandbox'|35:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            35:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            36:'--sandbox'|36:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            36:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            37:'--sandbox'|37:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            37:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            41:'--sandbox'|41:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            41:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            42:'--sandbox'|42:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            42:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            43:'--sandbox'|43:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            43:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            44:'--sandbox'|44:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            44:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            45:'--sandbox'|45:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            45:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            46:'--sandbox'|46:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            46:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            47:'--sandbox'|47:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            47:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            48:'--sandbox'|48:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            48:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            49:'--sandbox'|49:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            49:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            58:'--sandbox'|58:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            58:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            59:'--sandbox'|59:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            59:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            60:'--sandbox'|60:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            60:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            61:'--sandbox'|61:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            61:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            62:'--sandbox'|62:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            62:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            63:'--model') return 0 ;;
            63:'--sandbox'|63:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            63:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            64:'--sandbox'|64:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            64:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            69:'--sandbox'|69:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            69:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            70:'--sandbox'|70:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            70:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            71:'--sandbox'|71:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            71:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            72:'--sandbox'|72:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            72:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            73:'--sandbox'|73:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            73:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            80:'--sandbox'|80:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            80:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            81:'--sandbox'|81:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            81:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            82:'--sandbox'|82:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            82:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            83:'--sandbox'|83:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            83:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            84:'--sandbox'|84:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            84:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            85:'--sandbox'|85:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            85:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            86:'--sandbox'|86:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            86:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            87:'--sandbox'|87:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            87:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            97:'--sandbox'|97:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            97:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            98:'--sandbox'|98:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            98:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            99:'--sandbox'|99:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            99:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            100:'--sandbox'|100:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            100:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            106:'--sandbox'|106:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            106:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            107:'--sandbox'|107:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            107:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            108:'--sandbox'|108:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            108:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            109:'--sandbox'|109:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            109:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            110:'--sandbox'|110:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            110:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            116:'--sandbox'|116:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            116:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            117:'--sandbox'|117:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            117:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            118:'--sandbox'|118:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            118:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            123:'--sandbox'|123:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            123:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            124:'--sandbox'|124:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            124:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            125:'--sandbox'|125:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            125:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            126:'--sandbox'|126:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            126:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            127:'--sandbox'|127:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            127:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            128:'--sandbox'|128:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            128:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            129:'--sandbox'|129:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            129:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            130:'--sandbox'|130:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            130:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            131:'--sandbox'|131:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            131:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            139:'--sandbox'|139:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            139:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            140:'--sandbox'|140:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            140:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            141:'--sandbox'|141:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            141:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            146:'--sandbox'|146:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            146:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            147:'--sandbox'|147:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            147:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            148:'--sandbox'|148:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            148:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            149:'--sandbox'|149:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            149:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            150:'--sandbox'|150:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            150:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            157:'--sandbox'|157:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            157:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            158:'--sandbox'|158:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            158:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            159:'--router') __freedas_match "$cur" 'static' 'learned' 'off'; return 0 ;;
            159:'--model') return 0 ;;
            159:'--sandbox'|159:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            159:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            163:'--sandbox'|163:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            163:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            164:'--sandbox'|164:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            164:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            165:'--sandbox'|165:'-s') __freedas_match "$cur" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
            165:'--local-provider') __freedas_match "$cur" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
        esac
        if [ "${#COMPREPLY[@]}" -eq 0 ]; then
            compopt -o default 2>/dev/null || true
        fi
        return 0
    fi

    case "$cur" in
        --*=*)
            local eq_flag="${cur%%=*}"
            local eq_val="${cur#*=}"
            case "$node:$eq_flag" in
                0:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                0:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                0:'--session') return 0 ;;
                0:'--worktree') return 0 ;;
                0:'--agent') return 0 ;;
                0:'--model') return 0 ;;
                0:'--variant') return 0 ;;
                1:'--format') __freedas_match_eq "$eq_flag" "$eq_val" 'json' 'text'; return 0 ;;
                1:'--color') __freedas_match_eq "$eq_flag" "$eq_val" 'auto' 'always' 'never'; return 0 ;;
                1:'--attach') return 0 ;;
                1:'--title') return 0 ;;
                1:'--worktree') return 0 ;;
                1:'--session') return 0 ;;
                1:'--agent') return 0 ;;
                1:'--model') return 0 ;;
                1:'--variant') return 0 ;;
                1:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                1:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                2:'--format') __freedas_match_eq "$eq_flag" "$eq_val" 'json' 'text'; return 0 ;;
                2:'--color') __freedas_match_eq "$eq_flag" "$eq_val" 'auto' 'always' 'never'; return 0 ;;
                2:'--title') return 0 ;;
                2:'--worktree') return 0 ;;
                2:'--agent') return 0 ;;
                2:'--model') return 0 ;;
                2:'--variant') return 0 ;;
                2:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                2:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                3:'--format') __freedas_match_eq "$eq_flag" "$eq_val" 'json' 'text'; return 0 ;;
                3:'--color') __freedas_match_eq "$eq_flag" "$eq_val" 'auto' 'always' 'never'; return 0 ;;
                3:'--title') return 0 ;;
                3:'--worktree') return 0 ;;
                3:'--agent') return 0 ;;
                3:'--model') return 0 ;;
                3:'--variant') return 0 ;;
                3:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                3:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                4:'--title') return 0 ;;
                4:'--format') __freedas_match_eq "$eq_flag" "$eq_val" 'json' 'text'; return 0 ;;
                4:'--color') __freedas_match_eq "$eq_flag" "$eq_val" 'auto' 'always' 'never'; return 0 ;;
                4:'--worktree') return 0 ;;
                4:'--agent') return 0 ;;
                4:'--model') return 0 ;;
                4:'--variant') return 0 ;;
                4:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                4:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                10:'--title') return 0 ;;
                10:'--format') __freedas_match_eq "$eq_flag" "$eq_val" 'json' 'text'; return 0 ;;
                10:'--color') __freedas_match_eq "$eq_flag" "$eq_val" 'auto' 'always' 'never'; return 0 ;;
                10:'--model') return 0 ;;
                10:'--variant') return 0 ;;
                10:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                10:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                11:'--model') return 0 ;;
                11:'--variant') return 0 ;;
                11:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                11:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                12:'--model') return 0 ;;
                12:'--variant') return 0 ;;
                12:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                12:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                13:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                13:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                14:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                14:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                15:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                15:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                19:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                19:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                20:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                20:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                21:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                21:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                22:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                22:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                23:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                23:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                29:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                29:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                30:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                30:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                31:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                31:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                32:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                32:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                33:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                33:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                34:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                34:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                35:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                35:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                36:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                36:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                37:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                37:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                41:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                41:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                42:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                42:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                43:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                43:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                44:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                44:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                45:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                45:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                46:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                46:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                47:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                47:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                48:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                48:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                49:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                49:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                58:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                58:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                59:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                59:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                60:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                60:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                61:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                61:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                62:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                62:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                63:'--model') return 0 ;;
                63:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                63:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                64:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                64:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                69:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                69:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                70:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                70:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                71:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                71:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                72:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                72:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                73:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                73:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                80:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                80:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                81:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                81:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                82:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                82:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                83:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                83:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                84:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                84:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                85:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                85:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                86:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                86:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                87:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                87:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                97:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                97:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                98:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                98:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                99:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                99:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                100:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                100:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                106:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                106:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                107:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                107:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                108:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                108:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                109:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                109:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                110:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                110:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                116:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                116:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                117:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                117:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                118:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                118:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                123:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                123:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                124:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                124:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                125:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                125:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                126:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                126:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                127:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                127:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                128:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                128:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                129:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                129:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                130:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                130:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                131:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                131:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                139:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                139:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                140:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                140:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                141:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                141:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                146:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                146:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                147:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                147:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                148:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                148:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                149:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                149:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                150:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                150:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                157:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                157:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                158:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                158:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                159:'--router') __freedas_match_eq "$eq_flag" "$eq_val" 'static' 'learned' 'off'; return 0 ;;
                159:'--model') return 0 ;;
                159:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                159:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                163:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                163:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                164:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                164:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
                165:'--sandbox') __freedas_match_eq "$eq_flag" "$eq_val" 'read-only' 'workspace-write' 'full-access'; return 0 ;;
                165:'--local-provider') __freedas_match_eq "$eq_flag" "$eq_val" 'ollama' 'lmstudio' 'lm-studio'; return 0 ;;
            esac
            if [ "${#COMPREPLY[@]}" -eq 0 ]; then
                compopt -o default 2>/dev/null || true
            fi
            return 0
            ;;
        -*)
            case "$node" in
                0) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--continue' '-c' '--session' '-S' '--fork' '--worktree' '--agent' '--model' '-m' '--variant' '--image' '-i' '--auto' '--dangerously-bypass-approvals-and-sandbox' '--yolo' '--manual' '--help' '-h' '--version' '-V' ;;
                1) __freedas_match "$cur" '--format' '--json' '--color' '--file' '-f' '--image' '-i' '--output-schema' '--output-last-message' '-o' '--ephemeral' '--skip-git-repo-check' '--ignore-user-config' '--ignore-rules' '--attach' '--title' '--worktree' '--continue' '-c' '--session' '-S' '--fork' '--agent' '--model' '-m' '--variant' '--auto' '--dangerously-bypass-approvals-and-sandbox' '--yolo' '--manual' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                2) __freedas_match "$cur" '--last' '--all' '--include-non-interactive' '--format' '--json' '--color' '--image' '-i' '--output-schema' '--output-last-message' '-o' '--ephemeral' '--skip-git-repo-check' '--ignore-user-config' '--ignore-rules' '--title' '--worktree' '--agent' '--model' '-m' '--variant' '--auto' '--dangerously-bypass-approvals-and-sandbox' '--yolo' '--manual' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                3) __freedas_match "$cur" '--last' '--all' '--include-non-interactive' '--format' '--json' '--color' '--image' '-i' '--output-schema' '--output-last-message' '-o' '--ephemeral' '--skip-git-repo-check' '--ignore-user-config' '--ignore-rules' '--title' '--worktree' '--agent' '--model' '-m' '--variant' '--auto' '--dangerously-bypass-approvals-and-sandbox' '--yolo' '--manual' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                4) __freedas_match "$cur" '--uncommitted' '--base' '--commit' '--title' '--format' '--json' '--color' '--image' '-i' '--output-schema' '--output-last-message' '-o' '--ephemeral' '--skip-git-repo-check' '--ignore-user-config' '--ignore-rules' '--worktree' '--agent' '--model' '-m' '--variant' '--auto' '--dangerously-bypass-approvals-and-sandbox' '--yolo' '--manual' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                10) __freedas_match "$cur" '--uncommitted' '--base' '--commit' '--title' '--format' '--json' '--color' '--output-last-message' '-o' '--ephemeral' '--model' '-m' '--variant' '--auto' '--dangerously-bypass-approvals-and-sandbox' '--yolo' '--manual' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                11) __freedas_match "$cur" '--last' '--all' '--include-non-interactive' '--model' '-m' '--variant' '--image' '-i' '--auto' '--dangerously-bypass-approvals-and-sandbox' '--yolo' '--manual' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                12) __freedas_match "$cur" '--last' '--all' '--include-non-interactive' '--model' '-m' '--variant' '--image' '-i' '--auto' '--dangerously-bypass-approvals-and-sandbox' '--yolo' '--manual' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                13) __freedas_match "$cur" '--check' '--3way' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                14) __freedas_match "$cur" '--with-api-key' '--device-auth' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                15) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                19) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                20) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                21) __freedas_match "$cur" '--json' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                22) __freedas_match "$cur" '--project' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                23) __freedas_match "$cur" '--project' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                29) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                30) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                31) __freedas_match "$cur" '--yes' '-y' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                32) __freedas_match "$cur" '--json' '--summary' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                33) __freedas_match "$cur" '--mode' '--network' '--print-profile' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                34) __freedas_match "$cur" '--bin-name' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                35) __freedas_match "$cur" '--target' '--json' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                36) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                37) __freedas_match "$cur" '--rules' '-r' '--json' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                41) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                42) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                43) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                44) __freedas_match "$cur" '--all' '--archived' '--json' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                45) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                46) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                47) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                48) __freedas_match "$cur" '--at' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                49) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                58) __freedas_match "$cur" '--unsanitized' '--output' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                59) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                60) __freedas_match "$cur" '--days' '--tools' '--models' '--project' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                61) __freedas_match "$cur" '--json' '--dir' '--memory' '--global' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                62) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                63) __freedas_match "$cur" '--global' '--id' '--description' '--mode' '--model' '--permission' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                64) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                69) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                70) __freedas_match "$cur" '--local' '--auto' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                71) __freedas_match "$cur" '--dir' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                72) __freedas_match "$cur" '--global' '--force' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                73) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                80) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                81) __freedas_match "$cur" '--json' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                82) __freedas_match "$cur" '--json' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                83) __freedas_match "$cur" '--url' '--env' '--bearer-token-env-var' '--global' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                84) __freedas_match "$cur" '--global' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                85) __freedas_match "$cur" '--oauth-client-id' '--oauth-client-secret' '--scopes' '--no-browser' '--device-auth' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                86) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                87) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                97) __freedas_match "$cur" '--global' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                98) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                99) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                100) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                106) __freedas_match "$cur" '--json' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                107) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                108) __freedas_match "$cur" '--with-api-key' '--device-auth' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                109) __freedas_match "$cur" '--json' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                110) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                116) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                117) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                118) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                123) __freedas_match "$cur" '--port' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                124) __freedas_match "$cur" '--port' '--hostname' '--cors' '--allow-remote' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                125) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                126) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                127) __freedas_match "$cur" '--foreground' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                128) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                129) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                130) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                131) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                139) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                140) __freedas_match "$cur" '--last' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                141) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                146) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                147) __freedas_match "$cur" '--global' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                148) __freedas_match "$cur" '--global' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                149) __freedas_match "$cur" '--global' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                150) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                157) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                158) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                159) __freedas_match "$cur" '--suite' '--repeat' '--router' '--model' '--json' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                163) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                164) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                165) __freedas_match "$cur" '--keep-config' '--keep-data' '--yes' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
            esac
            ;;
        *)
            case "$node" in
                0) __freedas_match "$cur" 'run' 'exec' 'e' 'review' 'resume' 'fork' 'apply' 'a' 'login' 'logout' 'features' 'archive' 'unarchive' 'delete' 'doctor' 'sandbox' 'completion' 'hooks' 'execpolicy' 'attach' 'pr' 'session' 'export' 'import' 'stats' 'sync' 'agent' 'skill' 'mcp' 'plugin' 'models' 'providers' 'workspace' 'web' 'serve' 'acp' 'relay' 'router' 'memory' 'rules' 'bench' 'debug' 'upgrade' 'uninstall' 'help' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--continue' '-c' '--session' '-S' '--fork' '--worktree' '--agent' '--model' '-m' '--variant' '--image' '-i' '--auto' '--dangerously-bypass-approvals-and-sandbox' '--yolo' '--manual' '--help' '-h' '--version' '-V' ;;
                1) __freedas_match "$cur" 'resume' 'fork' 'review' 'help' '--format' '--json' '--color' '--file' '-f' '--image' '-i' '--output-schema' '--output-last-message' '-o' '--ephemeral' '--skip-git-repo-check' '--ignore-user-config' '--ignore-rules' '--attach' '--title' '--worktree' '--continue' '-c' '--session' '-S' '--fork' '--agent' '--model' '-m' '--variant' '--auto' '--dangerously-bypass-approvals-and-sandbox' '--yolo' '--manual' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                2) __freedas_match "$cur" '--last' '--all' '--include-non-interactive' '--format' '--json' '--color' '--image' '-i' '--output-schema' '--output-last-message' '-o' '--ephemeral' '--skip-git-repo-check' '--ignore-user-config' '--ignore-rules' '--title' '--worktree' '--agent' '--model' '-m' '--variant' '--auto' '--dangerously-bypass-approvals-and-sandbox' '--yolo' '--manual' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                3) __freedas_match "$cur" '--last' '--all' '--include-non-interactive' '--format' '--json' '--color' '--image' '-i' '--output-schema' '--output-last-message' '-o' '--ephemeral' '--skip-git-repo-check' '--ignore-user-config' '--ignore-rules' '--title' '--worktree' '--agent' '--model' '-m' '--variant' '--auto' '--dangerously-bypass-approvals-and-sandbox' '--yolo' '--manual' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                4) __freedas_match "$cur" '--uncommitted' '--base' '--commit' '--title' '--format' '--json' '--color' '--image' '-i' '--output-schema' '--output-last-message' '-o' '--ephemeral' '--skip-git-repo-check' '--ignore-user-config' '--ignore-rules' '--worktree' '--agent' '--model' '-m' '--variant' '--auto' '--dangerously-bypass-approvals-and-sandbox' '--yolo' '--manual' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                5) __freedas_match "$cur" 'resume' 'fork' 'review' 'help' ;;
                10) __freedas_match "$cur" '--uncommitted' '--base' '--commit' '--title' '--format' '--json' '--color' '--output-last-message' '-o' '--ephemeral' '--model' '-m' '--variant' '--auto' '--dangerously-bypass-approvals-and-sandbox' '--yolo' '--manual' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                11) __freedas_match "$cur" '--last' '--all' '--include-non-interactive' '--model' '-m' '--variant' '--image' '-i' '--auto' '--dangerously-bypass-approvals-and-sandbox' '--yolo' '--manual' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                12) __freedas_match "$cur" '--last' '--all' '--include-non-interactive' '--model' '-m' '--variant' '--image' '-i' '--auto' '--dangerously-bypass-approvals-and-sandbox' '--yolo' '--manual' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                13) __freedas_match "$cur" '--check' '--3way' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                14) __freedas_match "$cur" 'status' 'help' '--with-api-key' '--device-auth' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                15) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                16) __freedas_match "$cur" 'status' 'help' ;;
                19) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                20) __freedas_match "$cur" 'list' 'enable' 'disable' 'help' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                21) __freedas_match "$cur" '--json' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                22) __freedas_match "$cur" '--project' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                23) __freedas_match "$cur" '--project' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                24) __freedas_match "$cur" 'list' 'enable' 'disable' 'help' ;;
                29) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                30) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                31) __freedas_match "$cur" '--yes' '-y' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                32) __freedas_match "$cur" '--json' '--summary' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                33) __freedas_match "$cur" '--mode' '--network' '--print-profile' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                34) __freedas_match "$cur" '--bin-name' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                35) __freedas_match "$cur" '--target' '--json' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                36) __freedas_match "$cur" 'check' 'help' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                37) __freedas_match "$cur" '--rules' '-r' '--json' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                38) __freedas_match "$cur" 'check' 'help' ;;
                41) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                42) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                43) __freedas_match "$cur" 'list' 'delete' 'archive' 'unarchive' 'fork' 'rename' 'help' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                44) __freedas_match "$cur" '--all' '--archived' '--json' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                45) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                46) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                47) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                48) __freedas_match "$cur" '--at' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                49) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                50) __freedas_match "$cur" 'list' 'delete' 'archive' 'unarchive' 'fork' 'rename' 'help' ;;
                58) __freedas_match "$cur" '--unsanitized' '--output' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                59) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                60) __freedas_match "$cur" '--days' '--tools' '--models' '--project' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                61) __freedas_match "$cur" '--json' '--dir' '--memory' '--global' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                62) __freedas_match "$cur" 'create' 'list' 'help' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                63) __freedas_match "$cur" '--global' '--id' '--description' '--mode' '--model' '--permission' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                64) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                65) __freedas_match "$cur" 'create' 'list' 'help' ;;
                69) __freedas_match "$cur" 'list' 'push' 'pull' 'forget' 'help' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                70) __freedas_match "$cur" '--local' '--auto' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                71) __freedas_match "$cur" '--dir' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                72) __freedas_match "$cur" '--global' '--force' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                73) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                74) __freedas_match "$cur" 'list' 'push' 'pull' 'forget' 'help' ;;
                80) __freedas_match "$cur" 'list' 'get' 'add' 'remove' 'auth' 'login' 'logout' 'debug' 'help' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                81) __freedas_match "$cur" '--json' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                82) __freedas_match "$cur" '--json' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                83) __freedas_match "$cur" '--url' '--env' '--bearer-token-env-var' '--global' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                84) __freedas_match "$cur" '--global' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                85) __freedas_match "$cur" '--oauth-client-id' '--oauth-client-secret' '--scopes' '--no-browser' '--device-auth' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                86) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                87) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                88) __freedas_match "$cur" 'list' 'get' 'add' 'remove' 'auth' 'logout' 'debug' 'help' ;;
                97) __freedas_match "$cur" 'list' 'remove' 'update' 'help' '--global' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                98) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                99) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                100) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                101) __freedas_match "$cur" 'list' 'remove' 'update' 'help' ;;
                106) __freedas_match "$cur" '--json' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                107) __freedas_match "$cur" 'login' 'list' 'logout' 'help' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                108) __freedas_match "$cur" '--with-api-key' '--device-auth' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                109) __freedas_match "$cur" '--json' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                110) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                111) __freedas_match "$cur" 'login' 'list' 'logout' 'help' ;;
                116) __freedas_match "$cur" 'list' 'use' 'help' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                117) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                118) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                119) __freedas_match "$cur" 'list' 'use' 'help' ;;
                123) __freedas_match "$cur" '--port' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                124) __freedas_match "$cur" '--port' '--hostname' '--cors' '--allow-remote' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                125) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                126) __freedas_match "$cur" 'start' 'stop' 'share' 'unshare' 'status' 'help' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                127) __freedas_match "$cur" '--foreground' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                128) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                129) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                130) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                131) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                132) __freedas_match "$cur" 'start' 'stop' 'share' 'unshare' 'status' 'help' ;;
                139) __freedas_match "$cur" 'explain' 'stats' 'help' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                140) __freedas_match "$cur" '--last' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                141) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                142) __freedas_match "$cur" 'explain' 'stats' 'help' ;;
                146) __freedas_match "$cur" 'list' 'show' 'forget' 'export' 'help' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                147) __freedas_match "$cur" '--global' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                148) __freedas_match "$cur" '--global' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                149) __freedas_match "$cur" '--global' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                150) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                151) __freedas_match "$cur" 'list' 'show' 'forget' 'export' 'help' ;;
                157) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                158) __freedas_match "$cur" 'run' 'help' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                159) __freedas_match "$cur" '--suite' '--repeat' '--router' '--model' '--json' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                160) __freedas_match "$cur" 'run' 'help' ;;
                163) __freedas_match "$cur" 'paths' 'config' 'prompt' 'layers' 'db' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                164) __freedas_match "$cur" '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                165) __freedas_match "$cur" '--keep-config' '--keep-data' '--yes' '--cd' '-C' '--profile' '-p' '--config' '--set' '--sandbox' '-s' '--add-dir' '--full-auto' '--no-alt-screen' '--oss' '--local-provider' '--strict-config' '--help' '-h' ;;
                166) __freedas_match "$cur" 'run' 'review' 'resume' 'fork' 'apply' 'login' 'logout' 'features' 'archive' 'unarchive' 'delete' 'doctor' 'sandbox' 'completion' 'hooks' 'execpolicy' 'attach' 'pr' 'session' 'export' 'import' 'stats' 'sync' 'agent' 'skill' 'mcp' 'plugin' 'models' 'providers' 'workspace' 'web' 'serve' 'acp' 'relay' 'router' 'memory' 'rules' 'bench' 'debug' 'upgrade' 'uninstall' 'help' ;;
                167) __freedas_match "$cur" 'resume' 'fork' 'review' ;;
                175) __freedas_match "$cur" 'status' ;;
                178) __freedas_match "$cur" 'list' 'enable' 'disable' ;;
                189) __freedas_match "$cur" 'check' ;;
                193) __freedas_match "$cur" 'list' 'delete' 'archive' 'unarchive' 'fork' 'rename' ;;
                204) __freedas_match "$cur" 'create' 'list' ;;
                207) __freedas_match "$cur" 'list' 'push' 'pull' 'forget' ;;
                212) __freedas_match "$cur" 'list' 'get' 'add' 'remove' 'auth' 'logout' 'debug' ;;
                220) __freedas_match "$cur" 'list' 'remove' 'update' ;;
                225) __freedas_match "$cur" 'login' 'list' 'logout' ;;
                229) __freedas_match "$cur" 'list' 'use' ;;
                235) __freedas_match "$cur" 'start' 'stop' 'share' 'unshare' 'status' ;;
                241) __freedas_match "$cur" 'explain' 'stats' ;;
                244) __freedas_match "$cur" 'list' 'show' 'forget' 'export' ;;
                250) __freedas_match "$cur" 'run' ;;
            esac
            ;;
    esac

    if [ "${#COMPREPLY[@]}" -eq 0 ]; then
        compopt -o default 2>/dev/null || true
    fi
}

complete -F __freedas_complete 'freedas'
