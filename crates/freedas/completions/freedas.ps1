# PowerShell completion for freedas

$scriptBlock = {
    param($wordToComplete, $commandAst, $cursorPosition)

    $elements = $commandAst.CommandElements
    $tokens = @()
    for ($i = 1; $i -lt $elements.Count; $i++) {
        $el = $elements[$i]
        if ($el.Extent.EndOffset -lt $cursorPosition) {
            if ($el -is [System.Management.Automation.Language.StringConstantExpressionAst]) {
                $tokens += $el.Value
            } else {
                $tokens += $el.Extent.Text
            }
        }
    }

    $node = 0
    $afterDoubleDash = $false
    $activeFlag = $null

    for ($i = 0; $i -lt $tokens.Count; $i++) {
        $tok = $tokens[$i]
        if ($tok -eq '--') {
            $afterDoubleDash = $true
            break
        }
        if ($tok -like '--*=*') {
            continue
        }

        $takesVal = $false
        switch -CaseSensitive -Exact ("$($node):$tok") {
            '0:--cd' { $takesVal = $true; break }
            '0:-C' { $takesVal = $true; break }
            '0:--profile' { $takesVal = $true; break }
            '0:-p' { $takesVal = $true; break }
            '0:--config' { $takesVal = $true; break }
            '0:--set' { $takesVal = $true; break }
            '0:--sandbox' { $takesVal = $true; break }
            '0:-s' { $takesVal = $true; break }
            '0:--add-dir' { $takesVal = $true; break }
            '0:--local-provider' { $takesVal = $true; break }
            '0:--session' { $takesVal = $true; break }
            '0:-S' { $takesVal = $true; break }
            '0:--agent' { $takesVal = $true; break }
            '0:--model' { $takesVal = $true; break }
            '0:-m' { $takesVal = $true; break }
            '0:--variant' { $takesVal = $true; break }
            '0:--image' { $takesVal = $true; break }
            '0:-i' { $takesVal = $true; break }
            '1:--format' { $takesVal = $true; break }
            '1:--color' { $takesVal = $true; break }
            '1:--file' { $takesVal = $true; break }
            '1:-f' { $takesVal = $true; break }
            '1:--image' { $takesVal = $true; break }
            '1:-i' { $takesVal = $true; break }
            '1:--output-schema' { $takesVal = $true; break }
            '1:--output-last-message' { $takesVal = $true; break }
            '1:-o' { $takesVal = $true; break }
            '1:--attach' { $takesVal = $true; break }
            '1:--title' { $takesVal = $true; break }
            '1:--session' { $takesVal = $true; break }
            '1:-S' { $takesVal = $true; break }
            '1:--model' { $takesVal = $true; break }
            '1:-m' { $takesVal = $true; break }
            '1:--variant' { $takesVal = $true; break }
            '1:--cd' { $takesVal = $true; break }
            '1:-C' { $takesVal = $true; break }
            '1:--profile' { $takesVal = $true; break }
            '1:-p' { $takesVal = $true; break }
            '1:--config' { $takesVal = $true; break }
            '1:--set' { $takesVal = $true; break }
            '1:--sandbox' { $takesVal = $true; break }
            '1:-s' { $takesVal = $true; break }
            '1:--add-dir' { $takesVal = $true; break }
            '1:--local-provider' { $takesVal = $true; break }
            '1:--agent' { $takesVal = $true; break }
            '2:--format' { $takesVal = $true; break }
            '2:--color' { $takesVal = $true; break }
            '2:--image' { $takesVal = $true; break }
            '2:-i' { $takesVal = $true; break }
            '2:--output-schema' { $takesVal = $true; break }
            '2:--output-last-message' { $takesVal = $true; break }
            '2:-o' { $takesVal = $true; break }
            '2:--title' { $takesVal = $true; break }
            '2:--model' { $takesVal = $true; break }
            '2:-m' { $takesVal = $true; break }
            '2:--variant' { $takesVal = $true; break }
            '2:--cd' { $takesVal = $true; break }
            '2:-C' { $takesVal = $true; break }
            '2:--profile' { $takesVal = $true; break }
            '2:-p' { $takesVal = $true; break }
            '2:--config' { $takesVal = $true; break }
            '2:--set' { $takesVal = $true; break }
            '2:--sandbox' { $takesVal = $true; break }
            '2:-s' { $takesVal = $true; break }
            '2:--add-dir' { $takesVal = $true; break }
            '2:--local-provider' { $takesVal = $true; break }
            '2:--agent' { $takesVal = $true; break }
            '3:--format' { $takesVal = $true; break }
            '3:--color' { $takesVal = $true; break }
            '3:--image' { $takesVal = $true; break }
            '3:-i' { $takesVal = $true; break }
            '3:--output-schema' { $takesVal = $true; break }
            '3:--output-last-message' { $takesVal = $true; break }
            '3:-o' { $takesVal = $true; break }
            '3:--title' { $takesVal = $true; break }
            '3:--model' { $takesVal = $true; break }
            '3:-m' { $takesVal = $true; break }
            '3:--variant' { $takesVal = $true; break }
            '3:--cd' { $takesVal = $true; break }
            '3:-C' { $takesVal = $true; break }
            '3:--profile' { $takesVal = $true; break }
            '3:-p' { $takesVal = $true; break }
            '3:--config' { $takesVal = $true; break }
            '3:--set' { $takesVal = $true; break }
            '3:--sandbox' { $takesVal = $true; break }
            '3:-s' { $takesVal = $true; break }
            '3:--add-dir' { $takesVal = $true; break }
            '3:--local-provider' { $takesVal = $true; break }
            '3:--agent' { $takesVal = $true; break }
            '4:--base' { $takesVal = $true; break }
            '4:--commit' { $takesVal = $true; break }
            '4:--title' { $takesVal = $true; break }
            '4:--format' { $takesVal = $true; break }
            '4:--color' { $takesVal = $true; break }
            '4:--image' { $takesVal = $true; break }
            '4:-i' { $takesVal = $true; break }
            '4:--output-schema' { $takesVal = $true; break }
            '4:--output-last-message' { $takesVal = $true; break }
            '4:-o' { $takesVal = $true; break }
            '4:--model' { $takesVal = $true; break }
            '4:-m' { $takesVal = $true; break }
            '4:--variant' { $takesVal = $true; break }
            '4:--cd' { $takesVal = $true; break }
            '4:-C' { $takesVal = $true; break }
            '4:--profile' { $takesVal = $true; break }
            '4:-p' { $takesVal = $true; break }
            '4:--config' { $takesVal = $true; break }
            '4:--set' { $takesVal = $true; break }
            '4:--sandbox' { $takesVal = $true; break }
            '4:-s' { $takesVal = $true; break }
            '4:--add-dir' { $takesVal = $true; break }
            '4:--local-provider' { $takesVal = $true; break }
            '4:--agent' { $takesVal = $true; break }
            '10:--base' { $takesVal = $true; break }
            '10:--commit' { $takesVal = $true; break }
            '10:--title' { $takesVal = $true; break }
            '10:--format' { $takesVal = $true; break }
            '10:--color' { $takesVal = $true; break }
            '10:--output-last-message' { $takesVal = $true; break }
            '10:-o' { $takesVal = $true; break }
            '10:--model' { $takesVal = $true; break }
            '10:-m' { $takesVal = $true; break }
            '10:--variant' { $takesVal = $true; break }
            '10:--cd' { $takesVal = $true; break }
            '10:-C' { $takesVal = $true; break }
            '10:--profile' { $takesVal = $true; break }
            '10:-p' { $takesVal = $true; break }
            '10:--config' { $takesVal = $true; break }
            '10:--set' { $takesVal = $true; break }
            '10:--sandbox' { $takesVal = $true; break }
            '10:-s' { $takesVal = $true; break }
            '10:--add-dir' { $takesVal = $true; break }
            '10:--local-provider' { $takesVal = $true; break }
            '10:--agent' { $takesVal = $true; break }
            '11:--model' { $takesVal = $true; break }
            '11:-m' { $takesVal = $true; break }
            '11:--variant' { $takesVal = $true; break }
            '11:--image' { $takesVal = $true; break }
            '11:-i' { $takesVal = $true; break }
            '11:--cd' { $takesVal = $true; break }
            '11:-C' { $takesVal = $true; break }
            '11:--profile' { $takesVal = $true; break }
            '11:-p' { $takesVal = $true; break }
            '11:--config' { $takesVal = $true; break }
            '11:--set' { $takesVal = $true; break }
            '11:--sandbox' { $takesVal = $true; break }
            '11:-s' { $takesVal = $true; break }
            '11:--add-dir' { $takesVal = $true; break }
            '11:--local-provider' { $takesVal = $true; break }
            '11:--agent' { $takesVal = $true; break }
            '12:--model' { $takesVal = $true; break }
            '12:-m' { $takesVal = $true; break }
            '12:--variant' { $takesVal = $true; break }
            '12:--image' { $takesVal = $true; break }
            '12:-i' { $takesVal = $true; break }
            '12:--cd' { $takesVal = $true; break }
            '12:-C' { $takesVal = $true; break }
            '12:--profile' { $takesVal = $true; break }
            '12:-p' { $takesVal = $true; break }
            '12:--config' { $takesVal = $true; break }
            '12:--set' { $takesVal = $true; break }
            '12:--sandbox' { $takesVal = $true; break }
            '12:-s' { $takesVal = $true; break }
            '12:--add-dir' { $takesVal = $true; break }
            '12:--local-provider' { $takesVal = $true; break }
            '12:--agent' { $takesVal = $true; break }
            '13:--cd' { $takesVal = $true; break }
            '13:-C' { $takesVal = $true; break }
            '13:--profile' { $takesVal = $true; break }
            '13:-p' { $takesVal = $true; break }
            '13:--config' { $takesVal = $true; break }
            '13:--set' { $takesVal = $true; break }
            '13:--sandbox' { $takesVal = $true; break }
            '13:-s' { $takesVal = $true; break }
            '13:--add-dir' { $takesVal = $true; break }
            '13:--local-provider' { $takesVal = $true; break }
            '13:--agent' { $takesVal = $true; break }
            '14:--cd' { $takesVal = $true; break }
            '14:-C' { $takesVal = $true; break }
            '14:--profile' { $takesVal = $true; break }
            '14:-p' { $takesVal = $true; break }
            '14:--config' { $takesVal = $true; break }
            '14:--set' { $takesVal = $true; break }
            '14:--sandbox' { $takesVal = $true; break }
            '14:-s' { $takesVal = $true; break }
            '14:--add-dir' { $takesVal = $true; break }
            '14:--local-provider' { $takesVal = $true; break }
            '14:--agent' { $takesVal = $true; break }
            '15:--cd' { $takesVal = $true; break }
            '15:-C' { $takesVal = $true; break }
            '15:--profile' { $takesVal = $true; break }
            '15:-p' { $takesVal = $true; break }
            '15:--config' { $takesVal = $true; break }
            '15:--set' { $takesVal = $true; break }
            '15:--sandbox' { $takesVal = $true; break }
            '15:-s' { $takesVal = $true; break }
            '15:--add-dir' { $takesVal = $true; break }
            '15:--local-provider' { $takesVal = $true; break }
            '15:--agent' { $takesVal = $true; break }
            '19:--cd' { $takesVal = $true; break }
            '19:-C' { $takesVal = $true; break }
            '19:--profile' { $takesVal = $true; break }
            '19:-p' { $takesVal = $true; break }
            '19:--config' { $takesVal = $true; break }
            '19:--set' { $takesVal = $true; break }
            '19:--sandbox' { $takesVal = $true; break }
            '19:-s' { $takesVal = $true; break }
            '19:--add-dir' { $takesVal = $true; break }
            '19:--local-provider' { $takesVal = $true; break }
            '19:--agent' { $takesVal = $true; break }
            '20:--cd' { $takesVal = $true; break }
            '20:-C' { $takesVal = $true; break }
            '20:--profile' { $takesVal = $true; break }
            '20:-p' { $takesVal = $true; break }
            '20:--config' { $takesVal = $true; break }
            '20:--set' { $takesVal = $true; break }
            '20:--sandbox' { $takesVal = $true; break }
            '20:-s' { $takesVal = $true; break }
            '20:--add-dir' { $takesVal = $true; break }
            '20:--local-provider' { $takesVal = $true; break }
            '20:--agent' { $takesVal = $true; break }
            '21:--cd' { $takesVal = $true; break }
            '21:-C' { $takesVal = $true; break }
            '21:--profile' { $takesVal = $true; break }
            '21:-p' { $takesVal = $true; break }
            '21:--config' { $takesVal = $true; break }
            '21:--set' { $takesVal = $true; break }
            '21:--sandbox' { $takesVal = $true; break }
            '21:-s' { $takesVal = $true; break }
            '21:--add-dir' { $takesVal = $true; break }
            '21:--local-provider' { $takesVal = $true; break }
            '21:--agent' { $takesVal = $true; break }
            '22:--cd' { $takesVal = $true; break }
            '22:-C' { $takesVal = $true; break }
            '22:--profile' { $takesVal = $true; break }
            '22:-p' { $takesVal = $true; break }
            '22:--config' { $takesVal = $true; break }
            '22:--set' { $takesVal = $true; break }
            '22:--sandbox' { $takesVal = $true; break }
            '22:-s' { $takesVal = $true; break }
            '22:--add-dir' { $takesVal = $true; break }
            '22:--local-provider' { $takesVal = $true; break }
            '22:--agent' { $takesVal = $true; break }
            '23:--cd' { $takesVal = $true; break }
            '23:-C' { $takesVal = $true; break }
            '23:--profile' { $takesVal = $true; break }
            '23:-p' { $takesVal = $true; break }
            '23:--config' { $takesVal = $true; break }
            '23:--set' { $takesVal = $true; break }
            '23:--sandbox' { $takesVal = $true; break }
            '23:-s' { $takesVal = $true; break }
            '23:--add-dir' { $takesVal = $true; break }
            '23:--local-provider' { $takesVal = $true; break }
            '23:--agent' { $takesVal = $true; break }
            '29:--cd' { $takesVal = $true; break }
            '29:-C' { $takesVal = $true; break }
            '29:--profile' { $takesVal = $true; break }
            '29:-p' { $takesVal = $true; break }
            '29:--config' { $takesVal = $true; break }
            '29:--set' { $takesVal = $true; break }
            '29:--sandbox' { $takesVal = $true; break }
            '29:-s' { $takesVal = $true; break }
            '29:--add-dir' { $takesVal = $true; break }
            '29:--local-provider' { $takesVal = $true; break }
            '29:--agent' { $takesVal = $true; break }
            '30:--cd' { $takesVal = $true; break }
            '30:-C' { $takesVal = $true; break }
            '30:--profile' { $takesVal = $true; break }
            '30:-p' { $takesVal = $true; break }
            '30:--config' { $takesVal = $true; break }
            '30:--set' { $takesVal = $true; break }
            '30:--sandbox' { $takesVal = $true; break }
            '30:-s' { $takesVal = $true; break }
            '30:--add-dir' { $takesVal = $true; break }
            '30:--local-provider' { $takesVal = $true; break }
            '30:--agent' { $takesVal = $true; break }
            '31:--cd' { $takesVal = $true; break }
            '31:-C' { $takesVal = $true; break }
            '31:--profile' { $takesVal = $true; break }
            '31:-p' { $takesVal = $true; break }
            '31:--config' { $takesVal = $true; break }
            '31:--set' { $takesVal = $true; break }
            '31:--sandbox' { $takesVal = $true; break }
            '31:-s' { $takesVal = $true; break }
            '31:--add-dir' { $takesVal = $true; break }
            '31:--local-provider' { $takesVal = $true; break }
            '31:--agent' { $takesVal = $true; break }
            '32:--cd' { $takesVal = $true; break }
            '32:-C' { $takesVal = $true; break }
            '32:--profile' { $takesVal = $true; break }
            '32:-p' { $takesVal = $true; break }
            '32:--config' { $takesVal = $true; break }
            '32:--set' { $takesVal = $true; break }
            '32:--sandbox' { $takesVal = $true; break }
            '32:-s' { $takesVal = $true; break }
            '32:--add-dir' { $takesVal = $true; break }
            '32:--local-provider' { $takesVal = $true; break }
            '32:--agent' { $takesVal = $true; break }
            '33:--mode' { $takesVal = $true; break }
            '33:--network' { $takesVal = $true; break }
            '33:--cd' { $takesVal = $true; break }
            '33:-C' { $takesVal = $true; break }
            '33:--profile' { $takesVal = $true; break }
            '33:-p' { $takesVal = $true; break }
            '33:--config' { $takesVal = $true; break }
            '33:--set' { $takesVal = $true; break }
            '33:--sandbox' { $takesVal = $true; break }
            '33:-s' { $takesVal = $true; break }
            '33:--add-dir' { $takesVal = $true; break }
            '33:--local-provider' { $takesVal = $true; break }
            '33:--agent' { $takesVal = $true; break }
            '34:--bin-name' { $takesVal = $true; break }
            '34:--cd' { $takesVal = $true; break }
            '34:-C' { $takesVal = $true; break }
            '34:--profile' { $takesVal = $true; break }
            '34:-p' { $takesVal = $true; break }
            '34:--config' { $takesVal = $true; break }
            '34:--set' { $takesVal = $true; break }
            '34:--sandbox' { $takesVal = $true; break }
            '34:-s' { $takesVal = $true; break }
            '34:--add-dir' { $takesVal = $true; break }
            '34:--local-provider' { $takesVal = $true; break }
            '34:--agent' { $takesVal = $true; break }
            '35:--target' { $takesVal = $true; break }
            '35:--cd' { $takesVal = $true; break }
            '35:-C' { $takesVal = $true; break }
            '35:--profile' { $takesVal = $true; break }
            '35:-p' { $takesVal = $true; break }
            '35:--config' { $takesVal = $true; break }
            '35:--set' { $takesVal = $true; break }
            '35:--sandbox' { $takesVal = $true; break }
            '35:-s' { $takesVal = $true; break }
            '35:--add-dir' { $takesVal = $true; break }
            '35:--local-provider' { $takesVal = $true; break }
            '35:--agent' { $takesVal = $true; break }
            '36:--cd' { $takesVal = $true; break }
            '36:-C' { $takesVal = $true; break }
            '36:--profile' { $takesVal = $true; break }
            '36:-p' { $takesVal = $true; break }
            '36:--config' { $takesVal = $true; break }
            '36:--set' { $takesVal = $true; break }
            '36:--sandbox' { $takesVal = $true; break }
            '36:-s' { $takesVal = $true; break }
            '36:--add-dir' { $takesVal = $true; break }
            '36:--local-provider' { $takesVal = $true; break }
            '36:--agent' { $takesVal = $true; break }
            '37:--rules' { $takesVal = $true; break }
            '37:-r' { $takesVal = $true; break }
            '37:--cd' { $takesVal = $true; break }
            '37:-C' { $takesVal = $true; break }
            '37:--profile' { $takesVal = $true; break }
            '37:-p' { $takesVal = $true; break }
            '37:--config' { $takesVal = $true; break }
            '37:--set' { $takesVal = $true; break }
            '37:--sandbox' { $takesVal = $true; break }
            '37:-s' { $takesVal = $true; break }
            '37:--add-dir' { $takesVal = $true; break }
            '37:--local-provider' { $takesVal = $true; break }
            '37:--agent' { $takesVal = $true; break }
            '41:--session' { $takesVal = $true; break }
            '41:-S' { $takesVal = $true; break }
            '41:--cd' { $takesVal = $true; break }
            '41:-C' { $takesVal = $true; break }
            '41:--profile' { $takesVal = $true; break }
            '41:-p' { $takesVal = $true; break }
            '41:--config' { $takesVal = $true; break }
            '41:--set' { $takesVal = $true; break }
            '41:--sandbox' { $takesVal = $true; break }
            '41:-s' { $takesVal = $true; break }
            '41:--add-dir' { $takesVal = $true; break }
            '41:--local-provider' { $takesVal = $true; break }
            '41:--agent' { $takesVal = $true; break }
            '42:--cd' { $takesVal = $true; break }
            '42:-C' { $takesVal = $true; break }
            '42:--profile' { $takesVal = $true; break }
            '42:-p' { $takesVal = $true; break }
            '42:--config' { $takesVal = $true; break }
            '42:--set' { $takesVal = $true; break }
            '42:--sandbox' { $takesVal = $true; break }
            '42:-s' { $takesVal = $true; break }
            '42:--add-dir' { $takesVal = $true; break }
            '42:--local-provider' { $takesVal = $true; break }
            '42:--agent' { $takesVal = $true; break }
            '43:--cd' { $takesVal = $true; break }
            '43:-C' { $takesVal = $true; break }
            '43:--profile' { $takesVal = $true; break }
            '43:-p' { $takesVal = $true; break }
            '43:--config' { $takesVal = $true; break }
            '43:--set' { $takesVal = $true; break }
            '43:--sandbox' { $takesVal = $true; break }
            '43:-s' { $takesVal = $true; break }
            '43:--add-dir' { $takesVal = $true; break }
            '43:--local-provider' { $takesVal = $true; break }
            '43:--agent' { $takesVal = $true; break }
            '44:--cd' { $takesVal = $true; break }
            '44:-C' { $takesVal = $true; break }
            '44:--profile' { $takesVal = $true; break }
            '44:-p' { $takesVal = $true; break }
            '44:--config' { $takesVal = $true; break }
            '44:--set' { $takesVal = $true; break }
            '44:--sandbox' { $takesVal = $true; break }
            '44:-s' { $takesVal = $true; break }
            '44:--add-dir' { $takesVal = $true; break }
            '44:--local-provider' { $takesVal = $true; break }
            '44:--agent' { $takesVal = $true; break }
            '45:--cd' { $takesVal = $true; break }
            '45:-C' { $takesVal = $true; break }
            '45:--profile' { $takesVal = $true; break }
            '45:-p' { $takesVal = $true; break }
            '45:--config' { $takesVal = $true; break }
            '45:--set' { $takesVal = $true; break }
            '45:--sandbox' { $takesVal = $true; break }
            '45:-s' { $takesVal = $true; break }
            '45:--add-dir' { $takesVal = $true; break }
            '45:--local-provider' { $takesVal = $true; break }
            '45:--agent' { $takesVal = $true; break }
            '46:--cd' { $takesVal = $true; break }
            '46:-C' { $takesVal = $true; break }
            '46:--profile' { $takesVal = $true; break }
            '46:-p' { $takesVal = $true; break }
            '46:--config' { $takesVal = $true; break }
            '46:--set' { $takesVal = $true; break }
            '46:--sandbox' { $takesVal = $true; break }
            '46:-s' { $takesVal = $true; break }
            '46:--add-dir' { $takesVal = $true; break }
            '46:--local-provider' { $takesVal = $true; break }
            '46:--agent' { $takesVal = $true; break }
            '47:--cd' { $takesVal = $true; break }
            '47:-C' { $takesVal = $true; break }
            '47:--profile' { $takesVal = $true; break }
            '47:-p' { $takesVal = $true; break }
            '47:--config' { $takesVal = $true; break }
            '47:--set' { $takesVal = $true; break }
            '47:--sandbox' { $takesVal = $true; break }
            '47:-s' { $takesVal = $true; break }
            '47:--add-dir' { $takesVal = $true; break }
            '47:--local-provider' { $takesVal = $true; break }
            '47:--agent' { $takesVal = $true; break }
            '48:--at' { $takesVal = $true; break }
            '48:--cd' { $takesVal = $true; break }
            '48:-C' { $takesVal = $true; break }
            '48:--profile' { $takesVal = $true; break }
            '48:-p' { $takesVal = $true; break }
            '48:--config' { $takesVal = $true; break }
            '48:--set' { $takesVal = $true; break }
            '48:--sandbox' { $takesVal = $true; break }
            '48:-s' { $takesVal = $true; break }
            '48:--add-dir' { $takesVal = $true; break }
            '48:--local-provider' { $takesVal = $true; break }
            '48:--agent' { $takesVal = $true; break }
            '49:--cd' { $takesVal = $true; break }
            '49:-C' { $takesVal = $true; break }
            '49:--profile' { $takesVal = $true; break }
            '49:-p' { $takesVal = $true; break }
            '49:--config' { $takesVal = $true; break }
            '49:--set' { $takesVal = $true; break }
            '49:--sandbox' { $takesVal = $true; break }
            '49:-s' { $takesVal = $true; break }
            '49:--add-dir' { $takesVal = $true; break }
            '49:--local-provider' { $takesVal = $true; break }
            '49:--agent' { $takesVal = $true; break }
            '58:--output' { $takesVal = $true; break }
            '58:--cd' { $takesVal = $true; break }
            '58:-C' { $takesVal = $true; break }
            '58:--profile' { $takesVal = $true; break }
            '58:-p' { $takesVal = $true; break }
            '58:--config' { $takesVal = $true; break }
            '58:--set' { $takesVal = $true; break }
            '58:--sandbox' { $takesVal = $true; break }
            '58:-s' { $takesVal = $true; break }
            '58:--add-dir' { $takesVal = $true; break }
            '58:--local-provider' { $takesVal = $true; break }
            '58:--agent' { $takesVal = $true; break }
            '59:--cd' { $takesVal = $true; break }
            '59:-C' { $takesVal = $true; break }
            '59:--profile' { $takesVal = $true; break }
            '59:-p' { $takesVal = $true; break }
            '59:--config' { $takesVal = $true; break }
            '59:--set' { $takesVal = $true; break }
            '59:--sandbox' { $takesVal = $true; break }
            '59:-s' { $takesVal = $true; break }
            '59:--add-dir' { $takesVal = $true; break }
            '59:--local-provider' { $takesVal = $true; break }
            '59:--agent' { $takesVal = $true; break }
            '60:--days' { $takesVal = $true; break }
            '60:--project' { $takesVal = $true; break }
            '60:--cd' { $takesVal = $true; break }
            '60:-C' { $takesVal = $true; break }
            '60:--profile' { $takesVal = $true; break }
            '60:-p' { $takesVal = $true; break }
            '60:--config' { $takesVal = $true; break }
            '60:--set' { $takesVal = $true; break }
            '60:--sandbox' { $takesVal = $true; break }
            '60:-s' { $takesVal = $true; break }
            '60:--add-dir' { $takesVal = $true; break }
            '60:--local-provider' { $takesVal = $true; break }
            '60:--agent' { $takesVal = $true; break }
            '61:--dir' { $takesVal = $true; break }
            '61:--memory' { $takesVal = $true; break }
            '61:--cd' { $takesVal = $true; break }
            '61:-C' { $takesVal = $true; break }
            '61:--profile' { $takesVal = $true; break }
            '61:-p' { $takesVal = $true; break }
            '61:--config' { $takesVal = $true; break }
            '61:--set' { $takesVal = $true; break }
            '61:--sandbox' { $takesVal = $true; break }
            '61:-s' { $takesVal = $true; break }
            '61:--add-dir' { $takesVal = $true; break }
            '61:--local-provider' { $takesVal = $true; break }
            '61:--agent' { $takesVal = $true; break }
            '62:--cd' { $takesVal = $true; break }
            '62:-C' { $takesVal = $true; break }
            '62:--profile' { $takesVal = $true; break }
            '62:-p' { $takesVal = $true; break }
            '62:--config' { $takesVal = $true; break }
            '62:--set' { $takesVal = $true; break }
            '62:--sandbox' { $takesVal = $true; break }
            '62:-s' { $takesVal = $true; break }
            '62:--add-dir' { $takesVal = $true; break }
            '62:--local-provider' { $takesVal = $true; break }
            '62:--agent' { $takesVal = $true; break }
            '63:--id' { $takesVal = $true; break }
            '63:--description' { $takesVal = $true; break }
            '63:--mode' { $takesVal = $true; break }
            '63:--model' { $takesVal = $true; break }
            '63:--permission' { $takesVal = $true; break }
            '63:--cd' { $takesVal = $true; break }
            '63:-C' { $takesVal = $true; break }
            '63:--profile' { $takesVal = $true; break }
            '63:-p' { $takesVal = $true; break }
            '63:--config' { $takesVal = $true; break }
            '63:--set' { $takesVal = $true; break }
            '63:--sandbox' { $takesVal = $true; break }
            '63:-s' { $takesVal = $true; break }
            '63:--add-dir' { $takesVal = $true; break }
            '63:--local-provider' { $takesVal = $true; break }
            '63:--agent' { $takesVal = $true; break }
            '64:--cd' { $takesVal = $true; break }
            '64:-C' { $takesVal = $true; break }
            '64:--profile' { $takesVal = $true; break }
            '64:-p' { $takesVal = $true; break }
            '64:--config' { $takesVal = $true; break }
            '64:--set' { $takesVal = $true; break }
            '64:--sandbox' { $takesVal = $true; break }
            '64:-s' { $takesVal = $true; break }
            '64:--add-dir' { $takesVal = $true; break }
            '64:--local-provider' { $takesVal = $true; break }
            '64:--agent' { $takesVal = $true; break }
            '69:--cd' { $takesVal = $true; break }
            '69:-C' { $takesVal = $true; break }
            '69:--profile' { $takesVal = $true; break }
            '69:-p' { $takesVal = $true; break }
            '69:--config' { $takesVal = $true; break }
            '69:--set' { $takesVal = $true; break }
            '69:--sandbox' { $takesVal = $true; break }
            '69:-s' { $takesVal = $true; break }
            '69:--add-dir' { $takesVal = $true; break }
            '69:--local-provider' { $takesVal = $true; break }
            '69:--agent' { $takesVal = $true; break }
            '70:--cd' { $takesVal = $true; break }
            '70:-C' { $takesVal = $true; break }
            '70:--profile' { $takesVal = $true; break }
            '70:-p' { $takesVal = $true; break }
            '70:--config' { $takesVal = $true; break }
            '70:--set' { $takesVal = $true; break }
            '70:--sandbox' { $takesVal = $true; break }
            '70:-s' { $takesVal = $true; break }
            '70:--add-dir' { $takesVal = $true; break }
            '70:--local-provider' { $takesVal = $true; break }
            '70:--agent' { $takesVal = $true; break }
            '71:--dir' { $takesVal = $true; break }
            '71:--cd' { $takesVal = $true; break }
            '71:-C' { $takesVal = $true; break }
            '71:--profile' { $takesVal = $true; break }
            '71:-p' { $takesVal = $true; break }
            '71:--config' { $takesVal = $true; break }
            '71:--set' { $takesVal = $true; break }
            '71:--sandbox' { $takesVal = $true; break }
            '71:-s' { $takesVal = $true; break }
            '71:--add-dir' { $takesVal = $true; break }
            '71:--local-provider' { $takesVal = $true; break }
            '71:--agent' { $takesVal = $true; break }
            '72:--cd' { $takesVal = $true; break }
            '72:-C' { $takesVal = $true; break }
            '72:--profile' { $takesVal = $true; break }
            '72:-p' { $takesVal = $true; break }
            '72:--config' { $takesVal = $true; break }
            '72:--set' { $takesVal = $true; break }
            '72:--sandbox' { $takesVal = $true; break }
            '72:-s' { $takesVal = $true; break }
            '72:--add-dir' { $takesVal = $true; break }
            '72:--local-provider' { $takesVal = $true; break }
            '72:--agent' { $takesVal = $true; break }
            '73:--cd' { $takesVal = $true; break }
            '73:-C' { $takesVal = $true; break }
            '73:--profile' { $takesVal = $true; break }
            '73:-p' { $takesVal = $true; break }
            '73:--config' { $takesVal = $true; break }
            '73:--set' { $takesVal = $true; break }
            '73:--sandbox' { $takesVal = $true; break }
            '73:-s' { $takesVal = $true; break }
            '73:--add-dir' { $takesVal = $true; break }
            '73:--local-provider' { $takesVal = $true; break }
            '73:--agent' { $takesVal = $true; break }
            '80:--cd' { $takesVal = $true; break }
            '80:-C' { $takesVal = $true; break }
            '80:--profile' { $takesVal = $true; break }
            '80:-p' { $takesVal = $true; break }
            '80:--config' { $takesVal = $true; break }
            '80:--set' { $takesVal = $true; break }
            '80:--sandbox' { $takesVal = $true; break }
            '80:-s' { $takesVal = $true; break }
            '80:--add-dir' { $takesVal = $true; break }
            '80:--local-provider' { $takesVal = $true; break }
            '80:--agent' { $takesVal = $true; break }
            '81:--cd' { $takesVal = $true; break }
            '81:-C' { $takesVal = $true; break }
            '81:--profile' { $takesVal = $true; break }
            '81:-p' { $takesVal = $true; break }
            '81:--config' { $takesVal = $true; break }
            '81:--set' { $takesVal = $true; break }
            '81:--sandbox' { $takesVal = $true; break }
            '81:-s' { $takesVal = $true; break }
            '81:--add-dir' { $takesVal = $true; break }
            '81:--local-provider' { $takesVal = $true; break }
            '81:--agent' { $takesVal = $true; break }
            '82:--cd' { $takesVal = $true; break }
            '82:-C' { $takesVal = $true; break }
            '82:--profile' { $takesVal = $true; break }
            '82:-p' { $takesVal = $true; break }
            '82:--config' { $takesVal = $true; break }
            '82:--set' { $takesVal = $true; break }
            '82:--sandbox' { $takesVal = $true; break }
            '82:-s' { $takesVal = $true; break }
            '82:--add-dir' { $takesVal = $true; break }
            '82:--local-provider' { $takesVal = $true; break }
            '82:--agent' { $takesVal = $true; break }
            '83:--url' { $takesVal = $true; break }
            '83:--env' { $takesVal = $true; break }
            '83:--bearer-token-env-var' { $takesVal = $true; break }
            '83:--cd' { $takesVal = $true; break }
            '83:-C' { $takesVal = $true; break }
            '83:--profile' { $takesVal = $true; break }
            '83:-p' { $takesVal = $true; break }
            '83:--config' { $takesVal = $true; break }
            '83:--set' { $takesVal = $true; break }
            '83:--sandbox' { $takesVal = $true; break }
            '83:-s' { $takesVal = $true; break }
            '83:--add-dir' { $takesVal = $true; break }
            '83:--local-provider' { $takesVal = $true; break }
            '83:--agent' { $takesVal = $true; break }
            '84:--cd' { $takesVal = $true; break }
            '84:-C' { $takesVal = $true; break }
            '84:--profile' { $takesVal = $true; break }
            '84:-p' { $takesVal = $true; break }
            '84:--config' { $takesVal = $true; break }
            '84:--set' { $takesVal = $true; break }
            '84:--sandbox' { $takesVal = $true; break }
            '84:-s' { $takesVal = $true; break }
            '84:--add-dir' { $takesVal = $true; break }
            '84:--local-provider' { $takesVal = $true; break }
            '84:--agent' { $takesVal = $true; break }
            '85:--oauth-client-id' { $takesVal = $true; break }
            '85:--oauth-client-secret' { $takesVal = $true; break }
            '85:--scopes' { $takesVal = $true; break }
            '85:--cd' { $takesVal = $true; break }
            '85:-C' { $takesVal = $true; break }
            '85:--profile' { $takesVal = $true; break }
            '85:-p' { $takesVal = $true; break }
            '85:--config' { $takesVal = $true; break }
            '85:--set' { $takesVal = $true; break }
            '85:--sandbox' { $takesVal = $true; break }
            '85:-s' { $takesVal = $true; break }
            '85:--add-dir' { $takesVal = $true; break }
            '85:--local-provider' { $takesVal = $true; break }
            '85:--agent' { $takesVal = $true; break }
            '86:--cd' { $takesVal = $true; break }
            '86:-C' { $takesVal = $true; break }
            '86:--profile' { $takesVal = $true; break }
            '86:-p' { $takesVal = $true; break }
            '86:--config' { $takesVal = $true; break }
            '86:--set' { $takesVal = $true; break }
            '86:--sandbox' { $takesVal = $true; break }
            '86:-s' { $takesVal = $true; break }
            '86:--add-dir' { $takesVal = $true; break }
            '86:--local-provider' { $takesVal = $true; break }
            '86:--agent' { $takesVal = $true; break }
            '87:--cd' { $takesVal = $true; break }
            '87:-C' { $takesVal = $true; break }
            '87:--profile' { $takesVal = $true; break }
            '87:-p' { $takesVal = $true; break }
            '87:--config' { $takesVal = $true; break }
            '87:--set' { $takesVal = $true; break }
            '87:--sandbox' { $takesVal = $true; break }
            '87:-s' { $takesVal = $true; break }
            '87:--add-dir' { $takesVal = $true; break }
            '87:--local-provider' { $takesVal = $true; break }
            '87:--agent' { $takesVal = $true; break }
            '97:--cd' { $takesVal = $true; break }
            '97:-C' { $takesVal = $true; break }
            '97:--profile' { $takesVal = $true; break }
            '97:-p' { $takesVal = $true; break }
            '97:--config' { $takesVal = $true; break }
            '97:--set' { $takesVal = $true; break }
            '97:--sandbox' { $takesVal = $true; break }
            '97:-s' { $takesVal = $true; break }
            '97:--add-dir' { $takesVal = $true; break }
            '97:--local-provider' { $takesVal = $true; break }
            '97:--agent' { $takesVal = $true; break }
            '98:--cd' { $takesVal = $true; break }
            '98:-C' { $takesVal = $true; break }
            '98:--profile' { $takesVal = $true; break }
            '98:-p' { $takesVal = $true; break }
            '98:--config' { $takesVal = $true; break }
            '98:--set' { $takesVal = $true; break }
            '98:--sandbox' { $takesVal = $true; break }
            '98:-s' { $takesVal = $true; break }
            '98:--add-dir' { $takesVal = $true; break }
            '98:--local-provider' { $takesVal = $true; break }
            '98:--agent' { $takesVal = $true; break }
            '99:--cd' { $takesVal = $true; break }
            '99:-C' { $takesVal = $true; break }
            '99:--profile' { $takesVal = $true; break }
            '99:-p' { $takesVal = $true; break }
            '99:--config' { $takesVal = $true; break }
            '99:--set' { $takesVal = $true; break }
            '99:--sandbox' { $takesVal = $true; break }
            '99:-s' { $takesVal = $true; break }
            '99:--add-dir' { $takesVal = $true; break }
            '99:--local-provider' { $takesVal = $true; break }
            '99:--agent' { $takesVal = $true; break }
            '100:--cd' { $takesVal = $true; break }
            '100:-C' { $takesVal = $true; break }
            '100:--profile' { $takesVal = $true; break }
            '100:-p' { $takesVal = $true; break }
            '100:--config' { $takesVal = $true; break }
            '100:--set' { $takesVal = $true; break }
            '100:--sandbox' { $takesVal = $true; break }
            '100:-s' { $takesVal = $true; break }
            '100:--add-dir' { $takesVal = $true; break }
            '100:--local-provider' { $takesVal = $true; break }
            '100:--agent' { $takesVal = $true; break }
            '106:--cd' { $takesVal = $true; break }
            '106:-C' { $takesVal = $true; break }
            '106:--profile' { $takesVal = $true; break }
            '106:-p' { $takesVal = $true; break }
            '106:--config' { $takesVal = $true; break }
            '106:--set' { $takesVal = $true; break }
            '106:--sandbox' { $takesVal = $true; break }
            '106:-s' { $takesVal = $true; break }
            '106:--add-dir' { $takesVal = $true; break }
            '106:--local-provider' { $takesVal = $true; break }
            '106:--agent' { $takesVal = $true; break }
            '107:--cd' { $takesVal = $true; break }
            '107:-C' { $takesVal = $true; break }
            '107:--profile' { $takesVal = $true; break }
            '107:-p' { $takesVal = $true; break }
            '107:--config' { $takesVal = $true; break }
            '107:--set' { $takesVal = $true; break }
            '107:--sandbox' { $takesVal = $true; break }
            '107:-s' { $takesVal = $true; break }
            '107:--add-dir' { $takesVal = $true; break }
            '107:--local-provider' { $takesVal = $true; break }
            '107:--agent' { $takesVal = $true; break }
            '108:--cd' { $takesVal = $true; break }
            '108:-C' { $takesVal = $true; break }
            '108:--profile' { $takesVal = $true; break }
            '108:-p' { $takesVal = $true; break }
            '108:--config' { $takesVal = $true; break }
            '108:--set' { $takesVal = $true; break }
            '108:--sandbox' { $takesVal = $true; break }
            '108:-s' { $takesVal = $true; break }
            '108:--add-dir' { $takesVal = $true; break }
            '108:--local-provider' { $takesVal = $true; break }
            '108:--agent' { $takesVal = $true; break }
            '109:--cd' { $takesVal = $true; break }
            '109:-C' { $takesVal = $true; break }
            '109:--profile' { $takesVal = $true; break }
            '109:-p' { $takesVal = $true; break }
            '109:--config' { $takesVal = $true; break }
            '109:--set' { $takesVal = $true; break }
            '109:--sandbox' { $takesVal = $true; break }
            '109:-s' { $takesVal = $true; break }
            '109:--add-dir' { $takesVal = $true; break }
            '109:--local-provider' { $takesVal = $true; break }
            '109:--agent' { $takesVal = $true; break }
            '110:--cd' { $takesVal = $true; break }
            '110:-C' { $takesVal = $true; break }
            '110:--profile' { $takesVal = $true; break }
            '110:-p' { $takesVal = $true; break }
            '110:--config' { $takesVal = $true; break }
            '110:--set' { $takesVal = $true; break }
            '110:--sandbox' { $takesVal = $true; break }
            '110:-s' { $takesVal = $true; break }
            '110:--add-dir' { $takesVal = $true; break }
            '110:--local-provider' { $takesVal = $true; break }
            '110:--agent' { $takesVal = $true; break }
            '116:--cd' { $takesVal = $true; break }
            '116:-C' { $takesVal = $true; break }
            '116:--profile' { $takesVal = $true; break }
            '116:-p' { $takesVal = $true; break }
            '116:--config' { $takesVal = $true; break }
            '116:--set' { $takesVal = $true; break }
            '116:--sandbox' { $takesVal = $true; break }
            '116:-s' { $takesVal = $true; break }
            '116:--add-dir' { $takesVal = $true; break }
            '116:--local-provider' { $takesVal = $true; break }
            '116:--agent' { $takesVal = $true; break }
            '117:--cd' { $takesVal = $true; break }
            '117:-C' { $takesVal = $true; break }
            '117:--profile' { $takesVal = $true; break }
            '117:-p' { $takesVal = $true; break }
            '117:--config' { $takesVal = $true; break }
            '117:--set' { $takesVal = $true; break }
            '117:--sandbox' { $takesVal = $true; break }
            '117:-s' { $takesVal = $true; break }
            '117:--add-dir' { $takesVal = $true; break }
            '117:--local-provider' { $takesVal = $true; break }
            '117:--agent' { $takesVal = $true; break }
            '118:--cd' { $takesVal = $true; break }
            '118:-C' { $takesVal = $true; break }
            '118:--profile' { $takesVal = $true; break }
            '118:-p' { $takesVal = $true; break }
            '118:--config' { $takesVal = $true; break }
            '118:--set' { $takesVal = $true; break }
            '118:--sandbox' { $takesVal = $true; break }
            '118:-s' { $takesVal = $true; break }
            '118:--add-dir' { $takesVal = $true; break }
            '118:--local-provider' { $takesVal = $true; break }
            '118:--agent' { $takesVal = $true; break }
            '123:--port' { $takesVal = $true; break }
            '123:--cd' { $takesVal = $true; break }
            '123:-C' { $takesVal = $true; break }
            '123:--profile' { $takesVal = $true; break }
            '123:-p' { $takesVal = $true; break }
            '123:--config' { $takesVal = $true; break }
            '123:--set' { $takesVal = $true; break }
            '123:--sandbox' { $takesVal = $true; break }
            '123:-s' { $takesVal = $true; break }
            '123:--add-dir' { $takesVal = $true; break }
            '123:--local-provider' { $takesVal = $true; break }
            '123:--agent' { $takesVal = $true; break }
            '124:--port' { $takesVal = $true; break }
            '124:--hostname' { $takesVal = $true; break }
            '124:--cors' { $takesVal = $true; break }
            '124:--cd' { $takesVal = $true; break }
            '124:-C' { $takesVal = $true; break }
            '124:--profile' { $takesVal = $true; break }
            '124:-p' { $takesVal = $true; break }
            '124:--config' { $takesVal = $true; break }
            '124:--set' { $takesVal = $true; break }
            '124:--sandbox' { $takesVal = $true; break }
            '124:-s' { $takesVal = $true; break }
            '124:--add-dir' { $takesVal = $true; break }
            '124:--local-provider' { $takesVal = $true; break }
            '124:--agent' { $takesVal = $true; break }
            '125:--cd' { $takesVal = $true; break }
            '125:-C' { $takesVal = $true; break }
            '125:--profile' { $takesVal = $true; break }
            '125:-p' { $takesVal = $true; break }
            '125:--config' { $takesVal = $true; break }
            '125:--set' { $takesVal = $true; break }
            '125:--sandbox' { $takesVal = $true; break }
            '125:-s' { $takesVal = $true; break }
            '125:--add-dir' { $takesVal = $true; break }
            '125:--local-provider' { $takesVal = $true; break }
            '125:--agent' { $takesVal = $true; break }
            '126:--cd' { $takesVal = $true; break }
            '126:-C' { $takesVal = $true; break }
            '126:--profile' { $takesVal = $true; break }
            '126:-p' { $takesVal = $true; break }
            '126:--config' { $takesVal = $true; break }
            '126:--set' { $takesVal = $true; break }
            '126:--sandbox' { $takesVal = $true; break }
            '126:-s' { $takesVal = $true; break }
            '126:--add-dir' { $takesVal = $true; break }
            '126:--local-provider' { $takesVal = $true; break }
            '126:--agent' { $takesVal = $true; break }
            '127:--cd' { $takesVal = $true; break }
            '127:-C' { $takesVal = $true; break }
            '127:--profile' { $takesVal = $true; break }
            '127:-p' { $takesVal = $true; break }
            '127:--config' { $takesVal = $true; break }
            '127:--set' { $takesVal = $true; break }
            '127:--sandbox' { $takesVal = $true; break }
            '127:-s' { $takesVal = $true; break }
            '127:--add-dir' { $takesVal = $true; break }
            '127:--local-provider' { $takesVal = $true; break }
            '127:--agent' { $takesVal = $true; break }
            '128:--cd' { $takesVal = $true; break }
            '128:-C' { $takesVal = $true; break }
            '128:--profile' { $takesVal = $true; break }
            '128:-p' { $takesVal = $true; break }
            '128:--config' { $takesVal = $true; break }
            '128:--set' { $takesVal = $true; break }
            '128:--sandbox' { $takesVal = $true; break }
            '128:-s' { $takesVal = $true; break }
            '128:--add-dir' { $takesVal = $true; break }
            '128:--local-provider' { $takesVal = $true; break }
            '128:--agent' { $takesVal = $true; break }
            '129:--cd' { $takesVal = $true; break }
            '129:-C' { $takesVal = $true; break }
            '129:--profile' { $takesVal = $true; break }
            '129:-p' { $takesVal = $true; break }
            '129:--config' { $takesVal = $true; break }
            '129:--set' { $takesVal = $true; break }
            '129:--sandbox' { $takesVal = $true; break }
            '129:-s' { $takesVal = $true; break }
            '129:--add-dir' { $takesVal = $true; break }
            '129:--local-provider' { $takesVal = $true; break }
            '129:--agent' { $takesVal = $true; break }
            '130:--cd' { $takesVal = $true; break }
            '130:-C' { $takesVal = $true; break }
            '130:--profile' { $takesVal = $true; break }
            '130:-p' { $takesVal = $true; break }
            '130:--config' { $takesVal = $true; break }
            '130:--set' { $takesVal = $true; break }
            '130:--sandbox' { $takesVal = $true; break }
            '130:-s' { $takesVal = $true; break }
            '130:--add-dir' { $takesVal = $true; break }
            '130:--local-provider' { $takesVal = $true; break }
            '130:--agent' { $takesVal = $true; break }
            '131:--cd' { $takesVal = $true; break }
            '131:-C' { $takesVal = $true; break }
            '131:--profile' { $takesVal = $true; break }
            '131:-p' { $takesVal = $true; break }
            '131:--config' { $takesVal = $true; break }
            '131:--set' { $takesVal = $true; break }
            '131:--sandbox' { $takesVal = $true; break }
            '131:-s' { $takesVal = $true; break }
            '131:--add-dir' { $takesVal = $true; break }
            '131:--local-provider' { $takesVal = $true; break }
            '131:--agent' { $takesVal = $true; break }
            '139:--cd' { $takesVal = $true; break }
            '139:-C' { $takesVal = $true; break }
            '139:--profile' { $takesVal = $true; break }
            '139:-p' { $takesVal = $true; break }
            '139:--config' { $takesVal = $true; break }
            '139:--set' { $takesVal = $true; break }
            '139:--sandbox' { $takesVal = $true; break }
            '139:-s' { $takesVal = $true; break }
            '139:--add-dir' { $takesVal = $true; break }
            '139:--local-provider' { $takesVal = $true; break }
            '139:--agent' { $takesVal = $true; break }
            '140:--cd' { $takesVal = $true; break }
            '140:-C' { $takesVal = $true; break }
            '140:--profile' { $takesVal = $true; break }
            '140:-p' { $takesVal = $true; break }
            '140:--config' { $takesVal = $true; break }
            '140:--set' { $takesVal = $true; break }
            '140:--sandbox' { $takesVal = $true; break }
            '140:-s' { $takesVal = $true; break }
            '140:--add-dir' { $takesVal = $true; break }
            '140:--local-provider' { $takesVal = $true; break }
            '140:--agent' { $takesVal = $true; break }
            '141:--cd' { $takesVal = $true; break }
            '141:-C' { $takesVal = $true; break }
            '141:--profile' { $takesVal = $true; break }
            '141:-p' { $takesVal = $true; break }
            '141:--config' { $takesVal = $true; break }
            '141:--set' { $takesVal = $true; break }
            '141:--sandbox' { $takesVal = $true; break }
            '141:-s' { $takesVal = $true; break }
            '141:--add-dir' { $takesVal = $true; break }
            '141:--local-provider' { $takesVal = $true; break }
            '141:--agent' { $takesVal = $true; break }
            '146:--cd' { $takesVal = $true; break }
            '146:-C' { $takesVal = $true; break }
            '146:--profile' { $takesVal = $true; break }
            '146:-p' { $takesVal = $true; break }
            '146:--config' { $takesVal = $true; break }
            '146:--set' { $takesVal = $true; break }
            '146:--sandbox' { $takesVal = $true; break }
            '146:-s' { $takesVal = $true; break }
            '146:--add-dir' { $takesVal = $true; break }
            '146:--local-provider' { $takesVal = $true; break }
            '146:--agent' { $takesVal = $true; break }
            '147:--cd' { $takesVal = $true; break }
            '147:-C' { $takesVal = $true; break }
            '147:--profile' { $takesVal = $true; break }
            '147:-p' { $takesVal = $true; break }
            '147:--config' { $takesVal = $true; break }
            '147:--set' { $takesVal = $true; break }
            '147:--sandbox' { $takesVal = $true; break }
            '147:-s' { $takesVal = $true; break }
            '147:--add-dir' { $takesVal = $true; break }
            '147:--local-provider' { $takesVal = $true; break }
            '147:--agent' { $takesVal = $true; break }
            '148:--cd' { $takesVal = $true; break }
            '148:-C' { $takesVal = $true; break }
            '148:--profile' { $takesVal = $true; break }
            '148:-p' { $takesVal = $true; break }
            '148:--config' { $takesVal = $true; break }
            '148:--set' { $takesVal = $true; break }
            '148:--sandbox' { $takesVal = $true; break }
            '148:-s' { $takesVal = $true; break }
            '148:--add-dir' { $takesVal = $true; break }
            '148:--local-provider' { $takesVal = $true; break }
            '148:--agent' { $takesVal = $true; break }
            '149:--cd' { $takesVal = $true; break }
            '149:-C' { $takesVal = $true; break }
            '149:--profile' { $takesVal = $true; break }
            '149:-p' { $takesVal = $true; break }
            '149:--config' { $takesVal = $true; break }
            '149:--set' { $takesVal = $true; break }
            '149:--sandbox' { $takesVal = $true; break }
            '149:-s' { $takesVal = $true; break }
            '149:--add-dir' { $takesVal = $true; break }
            '149:--local-provider' { $takesVal = $true; break }
            '149:--agent' { $takesVal = $true; break }
            '150:--cd' { $takesVal = $true; break }
            '150:-C' { $takesVal = $true; break }
            '150:--profile' { $takesVal = $true; break }
            '150:-p' { $takesVal = $true; break }
            '150:--config' { $takesVal = $true; break }
            '150:--set' { $takesVal = $true; break }
            '150:--sandbox' { $takesVal = $true; break }
            '150:-s' { $takesVal = $true; break }
            '150:--add-dir' { $takesVal = $true; break }
            '150:--local-provider' { $takesVal = $true; break }
            '150:--agent' { $takesVal = $true; break }
            '157:--cd' { $takesVal = $true; break }
            '157:-C' { $takesVal = $true; break }
            '157:--profile' { $takesVal = $true; break }
            '157:-p' { $takesVal = $true; break }
            '157:--config' { $takesVal = $true; break }
            '157:--set' { $takesVal = $true; break }
            '157:--sandbox' { $takesVal = $true; break }
            '157:-s' { $takesVal = $true; break }
            '157:--add-dir' { $takesVal = $true; break }
            '157:--local-provider' { $takesVal = $true; break }
            '157:--agent' { $takesVal = $true; break }
            '158:--cd' { $takesVal = $true; break }
            '158:-C' { $takesVal = $true; break }
            '158:--profile' { $takesVal = $true; break }
            '158:-p' { $takesVal = $true; break }
            '158:--config' { $takesVal = $true; break }
            '158:--set' { $takesVal = $true; break }
            '158:--sandbox' { $takesVal = $true; break }
            '158:-s' { $takesVal = $true; break }
            '158:--add-dir' { $takesVal = $true; break }
            '158:--local-provider' { $takesVal = $true; break }
            '158:--agent' { $takesVal = $true; break }
            '159:--suite' { $takesVal = $true; break }
            '159:--repeat' { $takesVal = $true; break }
            '159:--router' { $takesVal = $true; break }
            '159:--model' { $takesVal = $true; break }
            '159:--cd' { $takesVal = $true; break }
            '159:-C' { $takesVal = $true; break }
            '159:--profile' { $takesVal = $true; break }
            '159:-p' { $takesVal = $true; break }
            '159:--config' { $takesVal = $true; break }
            '159:--set' { $takesVal = $true; break }
            '159:--sandbox' { $takesVal = $true; break }
            '159:-s' { $takesVal = $true; break }
            '159:--add-dir' { $takesVal = $true; break }
            '159:--local-provider' { $takesVal = $true; break }
            '159:--agent' { $takesVal = $true; break }
            '163:--cd' { $takesVal = $true; break }
            '163:-C' { $takesVal = $true; break }
            '163:--profile' { $takesVal = $true; break }
            '163:-p' { $takesVal = $true; break }
            '163:--config' { $takesVal = $true; break }
            '163:--set' { $takesVal = $true; break }
            '163:--sandbox' { $takesVal = $true; break }
            '163:-s' { $takesVal = $true; break }
            '163:--add-dir' { $takesVal = $true; break }
            '163:--local-provider' { $takesVal = $true; break }
            '163:--agent' { $takesVal = $true; break }
            '164:--cd' { $takesVal = $true; break }
            '164:-C' { $takesVal = $true; break }
            '164:--profile' { $takesVal = $true; break }
            '164:-p' { $takesVal = $true; break }
            '164:--config' { $takesVal = $true; break }
            '164:--set' { $takesVal = $true; break }
            '164:--sandbox' { $takesVal = $true; break }
            '164:-s' { $takesVal = $true; break }
            '164:--add-dir' { $takesVal = $true; break }
            '164:--local-provider' { $takesVal = $true; break }
            '164:--agent' { $takesVal = $true; break }
            '165:--cd' { $takesVal = $true; break }
            '165:-C' { $takesVal = $true; break }
            '165:--profile' { $takesVal = $true; break }
            '165:-p' { $takesVal = $true; break }
            '165:--config' { $takesVal = $true; break }
            '165:--set' { $takesVal = $true; break }
            '165:--sandbox' { $takesVal = $true; break }
            '165:-s' { $takesVal = $true; break }
            '165:--add-dir' { $takesVal = $true; break }
            '165:--local-provider' { $takesVal = $true; break }
            '165:--agent' { $takesVal = $true; break }
        }
        if ($takesVal) {
            if (($i + 1) -lt $tokens.Count) {
                $i++
                continue
            } else {
                $activeFlag = $tok
                break
            }
        }
        if ($tok.StartsWith('-')) {
            continue
        }

        switch -CaseSensitive -Exact ("$($node):$tok") {
            '0:run' { $node = 1; break }
            '0:exec' { $node = 1; break }
            '0:e' { $node = 1; break }
            '0:review' { $node = 10; break }
            '0:resume' { $node = 11; break }
            '0:fork' { $node = 12; break }
            '0:apply' { $node = 13; break }
            '0:a' { $node = 13; break }
            '0:login' { $node = 14; break }
            '0:logout' { $node = 19; break }
            '0:features' { $node = 20; break }
            '0:archive' { $node = 29; break }
            '0:unarchive' { $node = 30; break }
            '0:delete' { $node = 31; break }
            '0:doctor' { $node = 32; break }
            '0:sandbox' { $node = 33; break }
            '0:completion' { $node = 34; break }
            '0:hooks' { $node = 35; break }
            '0:execpolicy' { $node = 36; break }
            '0:attach' { $node = 41; break }
            '0:pr' { $node = 42; break }
            '0:session' { $node = 43; break }
            '0:export' { $node = 58; break }
            '0:import' { $node = 59; break }
            '0:stats' { $node = 60; break }
            '0:sync' { $node = 61; break }
            '0:agent' { $node = 62; break }
            '0:skill' { $node = 69; break }
            '0:mcp' { $node = 80; break }
            '0:plugin' { $node = 97; break }
            '0:models' { $node = 106; break }
            '0:providers' { $node = 107; break }
            '0:workspace' { $node = 116; break }
            '0:web' { $node = 123; break }
            '0:serve' { $node = 124; break }
            '0:acp' { $node = 125; break }
            '0:relay' { $node = 126; break }
            '0:router' { $node = 139; break }
            '0:memory' { $node = 146; break }
            '0:rules' { $node = 157; break }
            '0:bench' { $node = 158; break }
            '0:debug' { $node = 163; break }
            '0:upgrade' { $node = 164; break }
            '0:uninstall' { $node = 165; break }
            '0:help' { $node = 166; break }
            '1:resume' { $node = 2; break }
            '1:fork' { $node = 3; break }
            '1:review' { $node = 4; break }
            '1:help' { $node = 5; break }
            '5:resume' { $node = 6; break }
            '5:fork' { $node = 7; break }
            '5:review' { $node = 8; break }
            '5:help' { $node = 9; break }
            '14:status' { $node = 15; break }
            '14:help' { $node = 16; break }
            '16:status' { $node = 17; break }
            '16:help' { $node = 18; break }
            '20:list' { $node = 21; break }
            '20:enable' { $node = 22; break }
            '20:disable' { $node = 23; break }
            '20:help' { $node = 24; break }
            '24:list' { $node = 25; break }
            '24:enable' { $node = 26; break }
            '24:disable' { $node = 27; break }
            '24:help' { $node = 28; break }
            '36:check' { $node = 37; break }
            '36:help' { $node = 38; break }
            '38:check' { $node = 39; break }
            '38:help' { $node = 40; break }
            '43:list' { $node = 44; break }
            '43:delete' { $node = 45; break }
            '43:archive' { $node = 46; break }
            '43:unarchive' { $node = 47; break }
            '43:fork' { $node = 48; break }
            '43:rename' { $node = 49; break }
            '43:help' { $node = 50; break }
            '50:list' { $node = 51; break }
            '50:delete' { $node = 52; break }
            '50:archive' { $node = 53; break }
            '50:unarchive' { $node = 54; break }
            '50:fork' { $node = 55; break }
            '50:rename' { $node = 56; break }
            '50:help' { $node = 57; break }
            '62:create' { $node = 63; break }
            '62:list' { $node = 64; break }
            '62:help' { $node = 65; break }
            '65:create' { $node = 66; break }
            '65:list' { $node = 67; break }
            '65:help' { $node = 68; break }
            '69:list' { $node = 70; break }
            '69:push' { $node = 71; break }
            '69:pull' { $node = 72; break }
            '69:forget' { $node = 73; break }
            '69:help' { $node = 74; break }
            '74:list' { $node = 75; break }
            '74:push' { $node = 76; break }
            '74:pull' { $node = 77; break }
            '74:forget' { $node = 78; break }
            '74:help' { $node = 79; break }
            '80:list' { $node = 81; break }
            '80:get' { $node = 82; break }
            '80:add' { $node = 83; break }
            '80:remove' { $node = 84; break }
            '80:auth' { $node = 85; break }
            '80:login' { $node = 85; break }
            '80:logout' { $node = 86; break }
            '80:debug' { $node = 87; break }
            '80:help' { $node = 88; break }
            '88:list' { $node = 89; break }
            '88:get' { $node = 90; break }
            '88:add' { $node = 91; break }
            '88:remove' { $node = 92; break }
            '88:auth' { $node = 93; break }
            '88:logout' { $node = 94; break }
            '88:debug' { $node = 95; break }
            '88:help' { $node = 96; break }
            '97:list' { $node = 98; break }
            '97:remove' { $node = 99; break }
            '97:update' { $node = 100; break }
            '97:help' { $node = 101; break }
            '101:list' { $node = 102; break }
            '101:remove' { $node = 103; break }
            '101:update' { $node = 104; break }
            '101:help' { $node = 105; break }
            '107:login' { $node = 108; break }
            '107:list' { $node = 109; break }
            '107:logout' { $node = 110; break }
            '107:help' { $node = 111; break }
            '111:login' { $node = 112; break }
            '111:list' { $node = 113; break }
            '111:logout' { $node = 114; break }
            '111:help' { $node = 115; break }
            '116:list' { $node = 117; break }
            '116:use' { $node = 118; break }
            '116:help' { $node = 119; break }
            '119:list' { $node = 120; break }
            '119:use' { $node = 121; break }
            '119:help' { $node = 122; break }
            '126:start' { $node = 127; break }
            '126:stop' { $node = 128; break }
            '126:share' { $node = 129; break }
            '126:unshare' { $node = 130; break }
            '126:status' { $node = 131; break }
            '126:help' { $node = 132; break }
            '132:start' { $node = 133; break }
            '132:stop' { $node = 134; break }
            '132:share' { $node = 135; break }
            '132:unshare' { $node = 136; break }
            '132:status' { $node = 137; break }
            '132:help' { $node = 138; break }
            '139:explain' { $node = 140; break }
            '139:stats' { $node = 141; break }
            '139:help' { $node = 142; break }
            '142:explain' { $node = 143; break }
            '142:stats' { $node = 144; break }
            '142:help' { $node = 145; break }
            '146:list' { $node = 147; break }
            '146:show' { $node = 148; break }
            '146:forget' { $node = 149; break }
            '146:export' { $node = 150; break }
            '146:help' { $node = 151; break }
            '151:list' { $node = 152; break }
            '151:show' { $node = 153; break }
            '151:forget' { $node = 154; break }
            '151:export' { $node = 155; break }
            '151:help' { $node = 156; break }
            '158:run' { $node = 159; break }
            '158:help' { $node = 160; break }
            '160:run' { $node = 161; break }
            '160:help' { $node = 162; break }
            '166:run' { $node = 167; break }
            '166:review' { $node = 171; break }
            '166:resume' { $node = 172; break }
            '166:fork' { $node = 173; break }
            '166:apply' { $node = 174; break }
            '166:login' { $node = 175; break }
            '166:logout' { $node = 177; break }
            '166:features' { $node = 178; break }
            '166:archive' { $node = 182; break }
            '166:unarchive' { $node = 183; break }
            '166:delete' { $node = 184; break }
            '166:doctor' { $node = 185; break }
            '166:sandbox' { $node = 186; break }
            '166:completion' { $node = 187; break }
            '166:hooks' { $node = 188; break }
            '166:execpolicy' { $node = 189; break }
            '166:attach' { $node = 191; break }
            '166:pr' { $node = 192; break }
            '166:session' { $node = 193; break }
            '166:export' { $node = 200; break }
            '166:import' { $node = 201; break }
            '166:stats' { $node = 202; break }
            '166:sync' { $node = 203; break }
            '166:agent' { $node = 204; break }
            '166:skill' { $node = 207; break }
            '166:mcp' { $node = 212; break }
            '166:plugin' { $node = 220; break }
            '166:models' { $node = 224; break }
            '166:providers' { $node = 225; break }
            '166:workspace' { $node = 229; break }
            '166:web' { $node = 232; break }
            '166:serve' { $node = 233; break }
            '166:acp' { $node = 234; break }
            '166:relay' { $node = 235; break }
            '166:router' { $node = 241; break }
            '166:memory' { $node = 244; break }
            '166:rules' { $node = 249; break }
            '166:bench' { $node = 250; break }
            '166:debug' { $node = 252; break }
            '166:upgrade' { $node = 253; break }
            '166:uninstall' { $node = 254; break }
            '166:help' { $node = 255; break }
            '167:resume' { $node = 168; break }
            '167:fork' { $node = 169; break }
            '167:review' { $node = 170; break }
            '175:status' { $node = 176; break }
            '178:list' { $node = 179; break }
            '178:enable' { $node = 180; break }
            '178:disable' { $node = 181; break }
            '189:check' { $node = 190; break }
            '193:list' { $node = 194; break }
            '193:delete' { $node = 195; break }
            '193:archive' { $node = 196; break }
            '193:unarchive' { $node = 197; break }
            '193:fork' { $node = 198; break }
            '193:rename' { $node = 199; break }
            '204:create' { $node = 205; break }
            '204:list' { $node = 206; break }
            '207:list' { $node = 208; break }
            '207:push' { $node = 209; break }
            '207:pull' { $node = 210; break }
            '207:forget' { $node = 211; break }
            '212:list' { $node = 213; break }
            '212:get' { $node = 214; break }
            '212:add' { $node = 215; break }
            '212:remove' { $node = 216; break }
            '212:auth' { $node = 217; break }
            '212:logout' { $node = 218; break }
            '212:debug' { $node = 219; break }
            '220:list' { $node = 221; break }
            '220:remove' { $node = 222; break }
            '220:update' { $node = 223; break }
            '225:login' { $node = 226; break }
            '225:list' { $node = 227; break }
            '225:logout' { $node = 228; break }
            '229:list' { $node = 230; break }
            '229:use' { $node = 231; break }
            '235:start' { $node = 236; break }
            '235:stop' { $node = 237; break }
            '235:share' { $node = 238; break }
            '235:unshare' { $node = 239; break }
            '235:status' { $node = 240; break }
            '241:explain' { $node = 242; break }
            '241:stats' { $node = 243; break }
            '244:list' { $node = 245; break }
            '244:show' { $node = 246; break }
            '244:forget' { $node = 247; break }
            '244:export' { $node = 248; break }
            '250:run' { $node = 251; break }
        }
    }

    if ($afterDoubleDash) {
        return
    }

    $completions = @()

    if ($null -ne $activeFlag) {
        switch -CaseSensitive -Exact ("$($node):$activeFlag") {
            '0:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '0:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '0:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '1:--format' {
                $completions += [System.Management.Automation.CompletionResult]::new('json', 'json', 'ParameterValue', 'json')
                $completions += [System.Management.Automation.CompletionResult]::new('text', 'text', 'ParameterValue', 'text')
                break
            }
            '1:--color' {
                $completions += [System.Management.Automation.CompletionResult]::new('auto', 'auto', 'ParameterValue', 'auto')
                $completions += [System.Management.Automation.CompletionResult]::new('always', 'always', 'ParameterValue', 'always')
                $completions += [System.Management.Automation.CompletionResult]::new('never', 'never', 'ParameterValue', 'never')
                break
            }
            '1:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '1:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '1:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '2:--format' {
                $completions += [System.Management.Automation.CompletionResult]::new('json', 'json', 'ParameterValue', 'json')
                $completions += [System.Management.Automation.CompletionResult]::new('text', 'text', 'ParameterValue', 'text')
                break
            }
            '2:--color' {
                $completions += [System.Management.Automation.CompletionResult]::new('auto', 'auto', 'ParameterValue', 'auto')
                $completions += [System.Management.Automation.CompletionResult]::new('always', 'always', 'ParameterValue', 'always')
                $completions += [System.Management.Automation.CompletionResult]::new('never', 'never', 'ParameterValue', 'never')
                break
            }
            '2:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '2:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '2:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '3:--format' {
                $completions += [System.Management.Automation.CompletionResult]::new('json', 'json', 'ParameterValue', 'json')
                $completions += [System.Management.Automation.CompletionResult]::new('text', 'text', 'ParameterValue', 'text')
                break
            }
            '3:--color' {
                $completions += [System.Management.Automation.CompletionResult]::new('auto', 'auto', 'ParameterValue', 'auto')
                $completions += [System.Management.Automation.CompletionResult]::new('always', 'always', 'ParameterValue', 'always')
                $completions += [System.Management.Automation.CompletionResult]::new('never', 'never', 'ParameterValue', 'never')
                break
            }
            '3:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '3:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '3:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '4:--format' {
                $completions += [System.Management.Automation.CompletionResult]::new('json', 'json', 'ParameterValue', 'json')
                $completions += [System.Management.Automation.CompletionResult]::new('text', 'text', 'ParameterValue', 'text')
                break
            }
            '4:--color' {
                $completions += [System.Management.Automation.CompletionResult]::new('auto', 'auto', 'ParameterValue', 'auto')
                $completions += [System.Management.Automation.CompletionResult]::new('always', 'always', 'ParameterValue', 'always')
                $completions += [System.Management.Automation.CompletionResult]::new('never', 'never', 'ParameterValue', 'never')
                break
            }
            '4:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '4:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '4:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '10:--format' {
                $completions += [System.Management.Automation.CompletionResult]::new('json', 'json', 'ParameterValue', 'json')
                $completions += [System.Management.Automation.CompletionResult]::new('text', 'text', 'ParameterValue', 'text')
                break
            }
            '10:--color' {
                $completions += [System.Management.Automation.CompletionResult]::new('auto', 'auto', 'ParameterValue', 'auto')
                $completions += [System.Management.Automation.CompletionResult]::new('always', 'always', 'ParameterValue', 'always')
                $completions += [System.Management.Automation.CompletionResult]::new('never', 'never', 'ParameterValue', 'never')
                break
            }
            '10:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '10:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '10:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '11:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '11:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '11:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '12:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '12:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '12:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '13:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '13:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '13:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '14:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '14:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '14:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '15:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '15:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '15:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '19:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '19:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '19:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '20:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '20:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '20:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '21:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '21:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '21:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '22:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '22:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '22:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '23:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '23:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '23:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '29:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '29:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '29:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '30:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '30:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '30:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '31:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '31:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '31:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '32:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '32:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '32:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '33:--mode' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '33:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '33:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '33:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '34:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '34:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '34:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '35:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '35:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '35:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '36:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '36:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '36:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '37:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '37:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '37:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '41:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '41:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '41:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '42:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '42:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '42:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '43:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '43:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '43:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '44:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '44:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '44:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '45:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '45:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '45:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '46:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '46:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '46:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '47:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '47:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '47:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '48:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '48:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '48:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '49:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '49:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '49:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '58:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '58:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '58:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '59:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '59:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '59:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '60:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '60:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '60:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '61:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '61:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '61:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '62:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '62:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '62:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '63:--mode' {
                $completions += [System.Management.Automation.CompletionResult]::new('primary', 'primary', 'ParameterValue', 'primary')
                $completions += [System.Management.Automation.CompletionResult]::new('subagent', 'subagent', 'ParameterValue', 'subagent')
                $completions += [System.Management.Automation.CompletionResult]::new('all', 'all', 'ParameterValue', 'all')
                break
            }
            '63:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '63:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '63:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '64:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '64:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '64:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '69:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '69:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '69:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '70:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '70:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '70:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '71:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '71:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '71:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '72:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '72:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '72:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '73:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '73:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '73:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '80:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '80:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '80:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '81:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '81:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '81:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '82:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '82:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '82:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '83:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '83:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '83:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '84:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '84:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '84:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '85:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '85:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '85:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '86:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '86:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '86:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '87:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '87:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '87:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '97:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '97:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '97:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '98:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '98:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '98:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '99:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '99:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '99:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '100:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '100:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '100:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '106:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '106:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '106:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '107:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '107:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '107:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '108:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '108:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '108:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '109:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '109:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '109:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '110:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '110:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '110:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '116:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '116:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '116:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '117:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '117:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '117:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '118:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '118:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '118:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '123:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '123:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '123:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '124:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '124:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '124:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '125:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '125:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '125:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '126:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '126:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '126:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '127:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '127:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '127:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '128:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '128:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '128:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '129:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '129:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '129:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '130:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '130:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '130:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '131:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '131:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '131:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '139:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '139:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '139:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '140:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '140:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '140:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '141:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '141:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '141:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '146:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '146:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '146:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '147:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '147:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '147:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '148:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '148:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '148:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '149:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '149:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '149:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '150:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '150:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '150:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '157:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '157:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '157:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '158:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '158:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '158:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '159:--router' {
                $completions += [System.Management.Automation.CompletionResult]::new('static', 'static', 'ParameterValue', 'static')
                $completions += [System.Management.Automation.CompletionResult]::new('learned', 'learned', 'ParameterValue', 'learned')
                $completions += [System.Management.Automation.CompletionResult]::new('off', 'off', 'ParameterValue', 'off')
                break
            }
            '159:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '159:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '159:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '163:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '163:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '163:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '164:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '164:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '164:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
            '165:--sandbox' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '165:-s' {
                $completions += [System.Management.Automation.CompletionResult]::new('read-only', 'read-only', 'ParameterValue', 'read-only')
                $completions += [System.Management.Automation.CompletionResult]::new('workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                $completions += [System.Management.Automation.CompletionResult]::new('full-access', 'full-access', 'ParameterValue', 'full-access')
                break
            }
            '165:--local-provider' {
                $completions += [System.Management.Automation.CompletionResult]::new('ollama', 'ollama', 'ParameterValue', 'ollama')
                $completions += [System.Management.Automation.CompletionResult]::new('lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                $completions += [System.Management.Automation.CompletionResult]::new('lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                break
            }
        }
        $completions | Where-Object { $_.CompletionText.StartsWith($wordToComplete, [System.StringComparison]::Ordinal) }
        return
    }

    if ($wordToComplete -like '--*=*') {
        $eqIdx = $wordToComplete.IndexOf('=')
        $eqFlag = $wordToComplete.Substring(0, $eqIdx)
        $eqVal = $wordToComplete.Substring($eqIdx + 1)
        switch -CaseSensitive -Exact ("$($node):$eqFlag") {
            '0:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '0:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '1:--format' {
                if ('json'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'json', 'json', 'ParameterValue', 'json')
                }
                if ('text'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'text', 'text', 'ParameterValue', 'text')
                }
                break
            }
            '1:--color' {
                if ('auto'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'auto', 'auto', 'ParameterValue', 'auto')
                }
                if ('always'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'always', 'always', 'ParameterValue', 'always')
                }
                if ('never'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'never', 'never', 'ParameterValue', 'never')
                }
                break
            }
            '1:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '1:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '2:--format' {
                if ('json'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'json', 'json', 'ParameterValue', 'json')
                }
                if ('text'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'text', 'text', 'ParameterValue', 'text')
                }
                break
            }
            '2:--color' {
                if ('auto'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'auto', 'auto', 'ParameterValue', 'auto')
                }
                if ('always'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'always', 'always', 'ParameterValue', 'always')
                }
                if ('never'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'never', 'never', 'ParameterValue', 'never')
                }
                break
            }
            '2:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '2:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '3:--format' {
                if ('json'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'json', 'json', 'ParameterValue', 'json')
                }
                if ('text'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'text', 'text', 'ParameterValue', 'text')
                }
                break
            }
            '3:--color' {
                if ('auto'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'auto', 'auto', 'ParameterValue', 'auto')
                }
                if ('always'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'always', 'always', 'ParameterValue', 'always')
                }
                if ('never'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'never', 'never', 'ParameterValue', 'never')
                }
                break
            }
            '3:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '3:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '4:--format' {
                if ('json'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'json', 'json', 'ParameterValue', 'json')
                }
                if ('text'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'text', 'text', 'ParameterValue', 'text')
                }
                break
            }
            '4:--color' {
                if ('auto'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'auto', 'auto', 'ParameterValue', 'auto')
                }
                if ('always'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'always', 'always', 'ParameterValue', 'always')
                }
                if ('never'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'never', 'never', 'ParameterValue', 'never')
                }
                break
            }
            '4:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '4:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '10:--format' {
                if ('json'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'json', 'json', 'ParameterValue', 'json')
                }
                if ('text'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'text', 'text', 'ParameterValue', 'text')
                }
                break
            }
            '10:--color' {
                if ('auto'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'auto', 'auto', 'ParameterValue', 'auto')
                }
                if ('always'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'always', 'always', 'ParameterValue', 'always')
                }
                if ('never'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'never', 'never', 'ParameterValue', 'never')
                }
                break
            }
            '10:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '10:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '11:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '11:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '12:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '12:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '13:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '13:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '14:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '14:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '15:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '15:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '19:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '19:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '20:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '20:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '21:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '21:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '22:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '22:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '23:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '23:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '29:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '29:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '30:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '30:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '31:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '31:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '32:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '32:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '33:--mode' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '33:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '33:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '34:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '34:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '35:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '35:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '36:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '36:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '37:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '37:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '41:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '41:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '42:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '42:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '43:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '43:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '44:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '44:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '45:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '45:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '46:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '46:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '47:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '47:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '48:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '48:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '49:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '49:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '58:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '58:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '59:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '59:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '60:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '60:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '61:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '61:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '62:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '62:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '63:--mode' {
                if ('primary'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'primary', 'primary', 'ParameterValue', 'primary')
                }
                if ('subagent'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'subagent', 'subagent', 'ParameterValue', 'subagent')
                }
                if ('all'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'all', 'all', 'ParameterValue', 'all')
                }
                break
            }
            '63:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '63:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '64:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '64:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '69:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '69:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '70:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '70:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '71:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '71:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '72:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '72:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '73:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '73:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '80:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '80:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '81:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '81:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '82:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '82:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '83:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '83:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '84:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '84:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '85:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '85:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '86:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '86:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '87:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '87:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '97:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '97:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '98:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '98:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '99:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '99:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '100:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '100:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '106:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '106:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '107:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '107:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '108:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '108:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '109:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '109:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '110:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '110:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '116:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '116:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '117:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '117:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '118:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '118:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '123:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '123:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '124:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '124:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '125:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '125:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '126:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '126:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '127:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '127:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '128:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '128:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '129:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '129:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '130:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '130:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '131:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '131:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '139:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '139:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '140:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '140:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '141:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '141:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '146:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '146:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '147:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '147:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '148:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '148:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '149:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '149:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '150:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '150:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '157:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '157:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '158:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '158:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '159:--router' {
                if ('static'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'static', 'static', 'ParameterValue', 'static')
                }
                if ('learned'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'learned', 'learned', 'ParameterValue', 'learned')
                }
                if ('off'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'off', 'off', 'ParameterValue', 'off')
                }
                break
            }
            '159:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '159:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '163:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '163:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '164:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '164:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
            '165:--sandbox' {
                if ('read-only'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'read-only', 'read-only', 'ParameterValue', 'read-only')
                }
                if ('workspace-write'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'workspace-write', 'workspace-write', 'ParameterValue', 'workspace-write')
                }
                if ('full-access'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'full-access', 'full-access', 'ParameterValue', 'full-access')
                }
                break
            }
            '165:--local-provider' {
                if ('ollama'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'ollama', 'ollama', 'ParameterValue', 'ollama')
                }
                if ('lmstudio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lmstudio', 'lmstudio', 'ParameterValue', 'lmstudio')
                }
                if ('lm-studio'.StartsWith($eqVal, [System.StringComparison]::Ordinal)) {
                    $completions += [System.Management.Automation.CompletionResult]::new("$eqFlag=" + 'lm-studio', 'lm-studio', 'ParameterValue', 'lm-studio')
                }
                break
            }
        }
        $completions
        return
    }

    switch -Exact ($node) {
        0 {
            $completions += [System.Management.Automation.CompletionResult]::new('run', 'run', 'Command', 'Run one task headlessly')
            $completions += [System.Management.Automation.CompletionResult]::new('exec', 'exec', 'Command', 'Run one task headlessly')
            $completions += [System.Management.Automation.CompletionResult]::new('e', 'e', 'Command', 'Run one task headlessly')
            $completions += [System.Management.Automation.CompletionResult]::new('review', 'review', 'Command', 'Run a non-interactive code review against uncommitted changes, a branch, or a commit')
            $completions += [System.Management.Automation.CompletionResult]::new('resume', 'resume', 'Command', 'Resume a previous interactive session')
            $completions += [System.Management.Automation.CompletionResult]::new('fork', 'fork', 'Command', 'Fork a previous session and open it interactively')
            $completions += [System.Management.Automation.CompletionResult]::new('apply', 'apply', 'Command', 'Apply the latest diff from a session to the working tree')
            $completions += [System.Management.Automation.CompletionResult]::new('a', 'a', 'Command', 'Apply the latest diff from a session to the working tree')
            $completions += [System.Management.Automation.CompletionResult]::new('login', 'login', 'Command', 'Authenticate with a provider or check login status')
            $completions += [System.Management.Automation.CompletionResult]::new('logout', 'logout', 'Command', 'Remove stored provider credentials')
            $completions += [System.Management.Automation.CompletionResult]::new('features', 'features', 'Command', 'Inspect or toggle configuration feature flags')
            $completions += [System.Management.Automation.CompletionResult]::new('archive', 'archive', 'Command', 'Archive a saved session by ID')
            $completions += [System.Management.Automation.CompletionResult]::new('unarchive', 'unarchive', 'Command', 'Unarchive a saved session by ID')
            $completions += [System.Management.Automation.CompletionResult]::new('delete', 'delete', 'Command', 'Delete a saved session by ID')
            $completions += [System.Management.Automation.CompletionResult]::new('doctor', 'doctor', 'Command', 'Diagnose local installation, config, credentials, sandbox, and storage health')
            $completions += [System.Management.Automation.CompletionResult]::new('sandbox', 'sandbox', 'Command', 'Run a command inside Freedas''s OS sandbox')
            $completions += [System.Management.Automation.CompletionResult]::new('completion', 'completion', 'Command', 'Generate shell completion scripts (bash, zsh, fish, powershell, elvish)')
            $completions += [System.Management.Automation.CompletionResult]::new('hooks', 'hooks', 'Command', 'Inspect or test lifecycle hooks (`hooks.json`)')
            $completions += [System.Management.Automation.CompletionResult]::new('execpolicy', 'execpolicy', 'Command', 'Evaluate prefix execution policy rules (`.rules`)')
            $completions += [System.Management.Automation.CompletionResult]::new('attach', 'attach', 'Command', 'Stream live events from a running server')
            $completions += [System.Management.Automation.CompletionResult]::new('pr', 'pr', 'Command', 'Check out a pull request and start')
            $completions += [System.Management.Automation.CompletionResult]::new('session', 'session', 'Command', 'Session management')
            $completions += [System.Management.Automation.CompletionResult]::new('export', 'export', 'Command', 'Export a session as JSON')
            $completions += [System.Management.Automation.CompletionResult]::new('import', 'import', 'Command', 'Import a session JSON file')
            $completions += [System.Management.Automation.CompletionResult]::new('stats', 'stats', 'Command', 'Token and cost statistics')
            $completions += [System.Management.Automation.CompletionResult]::new('sync', 'sync', 'Command', 'Preview or apply import of instruction/skill files')
            $completions += [System.Management.Automation.CompletionResult]::new('agent', 'agent', 'Command', 'Agent management')
            $completions += [System.Management.Automation.CompletionResult]::new('skill', 'skill', 'Command', 'Skill registry')
            $completions += [System.Management.Automation.CompletionResult]::new('mcp', 'mcp', 'Command', 'MCP server management')
            $completions += [System.Management.Automation.CompletionResult]::new('plugin', 'plugin', 'Command', 'Plugins')
            $completions += [System.Management.Automation.CompletionResult]::new('models', 'models', 'Command', 'List models')
            $completions += [System.Management.Automation.CompletionResult]::new('providers', 'providers', 'Command', 'Provider credentials')
            $completions += [System.Management.Automation.CompletionResult]::new('workspace', 'workspace', 'Command', 'Workspace selection')
            $completions += [System.Management.Automation.CompletionResult]::new('web', 'web', 'Command', 'Start the local web interface')
            $completions += [System.Management.Automation.CompletionResult]::new('serve', 'serve', 'Command', 'Start the headless server')
            $completions += [System.Management.Automation.CompletionResult]::new('acp', 'acp', 'Command', 'Agent Client Protocol server over stdio')
            $completions += [System.Management.Automation.CompletionResult]::new('relay', 'relay', 'Command', 'Remote control relay')
            $completions += [System.Management.Automation.CompletionResult]::new('router', 'router', 'Command', 'Router diagnostics')
            $completions += [System.Management.Automation.CompletionResult]::new('memory', 'memory', 'Command', 'Memory management')
            $completions += [System.Management.Automation.CompletionResult]::new('rules', 'rules', 'Command', 'Print instructions for external coding agents invoking freedas')
            $completions += [System.Management.Automation.CompletionResult]::new('bench', 'bench', 'Command', 'Benchmark harness')
            $completions += [System.Management.Automation.CompletionResult]::new('debug', 'debug', 'Command', 'Print data/config/state paths, config layers, or prompt preview')
            $completions += [System.Management.Automation.CompletionResult]::new('upgrade', 'upgrade', 'Command', 'Upgrade to the latest version')
            $completions += [System.Management.Automation.CompletionResult]::new('uninstall', 'uninstall', 'Command', 'Uninstall')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--continue', '--continue', 'ParameterName', 'Continue the most recent session in this project')
            $completions += [System.Management.Automation.CompletionResult]::new('-c', '-c', 'ParameterName', 'Continue the most recent session in this project')
            $completions += [System.Management.Automation.CompletionResult]::new('--session', '--session', 'ParameterName', 'Resume a specific session ID')
            $completions += [System.Management.Automation.CompletionResult]::new('-S', '-S', 'ParameterName', 'Resume a specific session ID')
            $completions += [System.Management.Automation.CompletionResult]::new('--fork', '--fork', 'ParameterName', 'Fork the target session before launching the TUI')
            $completions += [System.Management.Automation.CompletionResult]::new('--worktree', '--worktree', 'ParameterName', 'Run inside a git worktree')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--model', '--model', 'ParameterName', 'Pin the model as `provider/model`')
            $completions += [System.Management.Automation.CompletionResult]::new('-m', '-m', 'ParameterName', 'Pin the model as `provider/model`')
            $completions += [System.Management.Automation.CompletionResult]::new('--variant', '--variant', 'ParameterName', 'Reasoning variant for the model')
            $completions += [System.Management.Automation.CompletionResult]::new('--image', '--image', 'ParameterName', 'Image(s) to attach to the initial prompt (png, jpeg, webp, gif)')
            $completions += [System.Management.Automation.CompletionResult]::new('-i', '-i', 'ParameterName', 'Image(s) to attach to the initial prompt (png, jpeg, webp, gif)')
            $completions += [System.Management.Automation.CompletionResult]::new('--auto', '--auto', 'ParameterName', 'Approve permission asks automatically (excludes explicit deny rules)')
            $completions += [System.Management.Automation.CompletionResult]::new('--dangerously-bypass-approvals-and-sandbox', '--dangerously-bypass-approvals-and-sandbox', 'ParameterName', 'Disable all permission approvals and OS sandbox isolation')
            $completions += [System.Management.Automation.CompletionResult]::new('--yolo', '--yolo', 'ParameterName', 'Disable all permission approvals and OS sandbox isolation')
            $completions += [System.Management.Automation.CompletionResult]::new('--manual', '--manual', 'ParameterName', 'Prompt before every permissioned action')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('--version', '--version', 'ParameterName', 'Print version')
            $completions += [System.Management.Automation.CompletionResult]::new('-V', '-V', 'ParameterName', 'Print version')
            break
        }
        1 {
            $completions += [System.Management.Automation.CompletionResult]::new('resume', 'resume', 'Command', 'Resume a previous session headlessly with a prompt')
            $completions += [System.Management.Automation.CompletionResult]::new('fork', 'fork', 'Command', 'Fork a previous session and send a prompt headlessly')
            $completions += [System.Management.Automation.CompletionResult]::new('review', 'review', 'Command', 'Run a non-interactive code review')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            $completions += [System.Management.Automation.CompletionResult]::new('--format', '--format', 'ParameterName', 'Output format (`text` or `json`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--json', '--json', 'ParameterName', 'Emit JSON Lines events to stdout (shorthand for `--format json`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--color', '--color', 'ParameterName', 'Colorize terminal output (`auto`, `always`, `never`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--file', '--file', 'ParameterName', 'File(s) to append to the prompt (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('-f', '-f', 'ParameterName', 'File(s) to append to the prompt (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--image', '--image', 'ParameterName', 'Image(s) to attach to the prompt (png, jpeg, webp, gif)')
            $completions += [System.Management.Automation.CompletionResult]::new('-i', '-i', 'ParameterName', 'Image(s) to attach to the prompt (png, jpeg, webp, gif)')
            $completions += [System.Management.Automation.CompletionResult]::new('--output-schema', '--output-schema', 'ParameterName', 'Path to a JSON Schema file enforcing the final response shape')
            $completions += [System.Management.Automation.CompletionResult]::new('--output-last-message', '--output-last-message', 'ParameterName', 'Write the final assistant message to a file')
            $completions += [System.Management.Automation.CompletionResult]::new('-o', '-o', 'ParameterName', 'Write the final assistant message to a file')
            $completions += [System.Management.Automation.CompletionResult]::new('--ephemeral', '--ephemeral', 'ParameterName', 'Run in memory without persisting session files to SQLite')
            $completions += [System.Management.Automation.CompletionResult]::new('--skip-git-repo-check', '--skip-git-repo-check', 'ParameterName', 'Allow running outside a git repository or trusted directory')
            $completions += [System.Management.Automation.CompletionResult]::new('--ignore-user-config', '--ignore-user-config', 'ParameterName', 'Ignore user global config files (auth and DB remain available)')
            $completions += [System.Management.Automation.CompletionResult]::new('--ignore-rules', '--ignore-rules', 'ParameterName', 'Ignore user execpolicy `.rules` files')
            $completions += [System.Management.Automation.CompletionResult]::new('--attach', '--attach', 'ParameterName', 'Attach to a running Freedas server URL instead of running locally')
            $completions += [System.Management.Automation.CompletionResult]::new('--title', '--title', 'ParameterName', 'Custom title for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--worktree', '--worktree', 'ParameterName', 'Run inside a git worktree (optional branch/worktree name)')
            $completions += [System.Management.Automation.CompletionResult]::new('--continue', '--continue', 'ParameterName', 'Continue the most recent session in this project')
            $completions += [System.Management.Automation.CompletionResult]::new('-c', '-c', 'ParameterName', 'Continue the most recent session in this project')
            $completions += [System.Management.Automation.CompletionResult]::new('--session', '--session', 'ParameterName', 'Resume a specific session ID')
            $completions += [System.Management.Automation.CompletionResult]::new('-S', '-S', 'ParameterName', 'Resume a specific session ID')
            $completions += [System.Management.Automation.CompletionResult]::new('--fork', '--fork', 'ParameterName', 'Fork the target session before running')
            $completions += [System.Management.Automation.CompletionResult]::new('--model', '--model', 'ParameterName', 'Pin the model as `provider/model`')
            $completions += [System.Management.Automation.CompletionResult]::new('-m', '-m', 'ParameterName', 'Pin the model as `provider/model`')
            $completions += [System.Management.Automation.CompletionResult]::new('--variant', '--variant', 'ParameterName', 'Reasoning variant for the model')
            $completions += [System.Management.Automation.CompletionResult]::new('--auto', '--auto', 'ParameterName', 'Approve permission asks automatically (excludes explicit deny rules)')
            $completions += [System.Management.Automation.CompletionResult]::new('--dangerously-bypass-approvals-and-sandbox', '--dangerously-bypass-approvals-and-sandbox', 'ParameterName', 'Disable all permission approvals and OS sandbox isolation')
            $completions += [System.Management.Automation.CompletionResult]::new('--yolo', '--yolo', 'ParameterName', 'Disable all permission approvals and OS sandbox isolation')
            $completions += [System.Management.Automation.CompletionResult]::new('--manual', '--manual', 'ParameterName', 'Prompt before every permissioned action')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        2 {
            $completions += [System.Management.Automation.CompletionResult]::new('--last', '--last', 'ParameterName', 'Resume the most recent session')
            $completions += [System.Management.Automation.CompletionResult]::new('--all', '--all', 'ParameterName', 'Search across all projects when selecting --last')
            $completions += [System.Management.Automation.CompletionResult]::new('--include-non-interactive', '--include-non-interactive', 'ParameterName', 'Include non-interactive and subagent sessions')
            $completions += [System.Management.Automation.CompletionResult]::new('--format', '--format', 'ParameterName', 'Output format (`text` or `json`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--json', '--json', 'ParameterName', 'Emit JSON Lines events to stdout (shorthand for `--format json`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--color', '--color', 'ParameterName', 'Colorize terminal output (`auto`, `always`, `never`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--image', '--image', 'ParameterName', 'Image(s) to attach to the prompt (png, jpeg, webp, gif)')
            $completions += [System.Management.Automation.CompletionResult]::new('-i', '-i', 'ParameterName', 'Image(s) to attach to the prompt (png, jpeg, webp, gif)')
            $completions += [System.Management.Automation.CompletionResult]::new('--output-schema', '--output-schema', 'ParameterName', 'Path to a JSON Schema file enforcing the final response shape')
            $completions += [System.Management.Automation.CompletionResult]::new('--output-last-message', '--output-last-message', 'ParameterName', 'Write the final assistant message to a file')
            $completions += [System.Management.Automation.CompletionResult]::new('-o', '-o', 'ParameterName', 'Write the final assistant message to a file')
            $completions += [System.Management.Automation.CompletionResult]::new('--ephemeral', '--ephemeral', 'ParameterName', 'Run in memory without persisting session files to SQLite')
            $completions += [System.Management.Automation.CompletionResult]::new('--skip-git-repo-check', '--skip-git-repo-check', 'ParameterName', 'Allow running outside a git repository or trusted directory')
            $completions += [System.Management.Automation.CompletionResult]::new('--ignore-user-config', '--ignore-user-config', 'ParameterName', 'Ignore user global config files (auth and DB remain available)')
            $completions += [System.Management.Automation.CompletionResult]::new('--ignore-rules', '--ignore-rules', 'ParameterName', 'Ignore user execpolicy `.rules` files')
            $completions += [System.Management.Automation.CompletionResult]::new('--title', '--title', 'ParameterName', 'Custom title for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--worktree', '--worktree', 'ParameterName', 'Run inside a git worktree (optional branch/worktree name)')
            $completions += [System.Management.Automation.CompletionResult]::new('--model', '--model', 'ParameterName', 'Pin the model as `provider/model`')
            $completions += [System.Management.Automation.CompletionResult]::new('-m', '-m', 'ParameterName', 'Pin the model as `provider/model`')
            $completions += [System.Management.Automation.CompletionResult]::new('--variant', '--variant', 'ParameterName', 'Reasoning variant for the model')
            $completions += [System.Management.Automation.CompletionResult]::new('--auto', '--auto', 'ParameterName', 'Approve permission asks automatically (excludes explicit deny rules)')
            $completions += [System.Management.Automation.CompletionResult]::new('--dangerously-bypass-approvals-and-sandbox', '--dangerously-bypass-approvals-and-sandbox', 'ParameterName', 'Disable all permission approvals and OS sandbox isolation')
            $completions += [System.Management.Automation.CompletionResult]::new('--yolo', '--yolo', 'ParameterName', 'Disable all permission approvals and OS sandbox isolation')
            $completions += [System.Management.Automation.CompletionResult]::new('--manual', '--manual', 'ParameterName', 'Prompt before every permissioned action')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        3 {
            $completions += [System.Management.Automation.CompletionResult]::new('--last', '--last', 'ParameterName', 'Fork the most recent session')
            $completions += [System.Management.Automation.CompletionResult]::new('--all', '--all', 'ParameterName', 'Search across all projects when selecting --last')
            $completions += [System.Management.Automation.CompletionResult]::new('--include-non-interactive', '--include-non-interactive', 'ParameterName', 'Include non-interactive and subagent sessions')
            $completions += [System.Management.Automation.CompletionResult]::new('--format', '--format', 'ParameterName', 'Output format (`text` or `json`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--json', '--json', 'ParameterName', 'Emit JSON Lines events to stdout (shorthand for `--format json`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--color', '--color', 'ParameterName', 'Colorize terminal output (`auto`, `always`, `never`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--image', '--image', 'ParameterName', 'Image(s) to attach to the prompt (png, jpeg, webp, gif)')
            $completions += [System.Management.Automation.CompletionResult]::new('-i', '-i', 'ParameterName', 'Image(s) to attach to the prompt (png, jpeg, webp, gif)')
            $completions += [System.Management.Automation.CompletionResult]::new('--output-schema', '--output-schema', 'ParameterName', 'Path to a JSON Schema file enforcing the final response shape')
            $completions += [System.Management.Automation.CompletionResult]::new('--output-last-message', '--output-last-message', 'ParameterName', 'Write the final assistant message to a file')
            $completions += [System.Management.Automation.CompletionResult]::new('-o', '-o', 'ParameterName', 'Write the final assistant message to a file')
            $completions += [System.Management.Automation.CompletionResult]::new('--ephemeral', '--ephemeral', 'ParameterName', 'Run in memory without persisting session files to SQLite')
            $completions += [System.Management.Automation.CompletionResult]::new('--skip-git-repo-check', '--skip-git-repo-check', 'ParameterName', 'Allow running outside a git repository or trusted directory')
            $completions += [System.Management.Automation.CompletionResult]::new('--ignore-user-config', '--ignore-user-config', 'ParameterName', 'Ignore user global config files (auth and DB remain available)')
            $completions += [System.Management.Automation.CompletionResult]::new('--ignore-rules', '--ignore-rules', 'ParameterName', 'Ignore user execpolicy `.rules` files')
            $completions += [System.Management.Automation.CompletionResult]::new('--title', '--title', 'ParameterName', 'Custom title for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--worktree', '--worktree', 'ParameterName', 'Run inside a git worktree (optional branch/worktree name)')
            $completions += [System.Management.Automation.CompletionResult]::new('--model', '--model', 'ParameterName', 'Pin the model as `provider/model`')
            $completions += [System.Management.Automation.CompletionResult]::new('-m', '-m', 'ParameterName', 'Pin the model as `provider/model`')
            $completions += [System.Management.Automation.CompletionResult]::new('--variant', '--variant', 'ParameterName', 'Reasoning variant for the model')
            $completions += [System.Management.Automation.CompletionResult]::new('--auto', '--auto', 'ParameterName', 'Approve permission asks automatically (excludes explicit deny rules)')
            $completions += [System.Management.Automation.CompletionResult]::new('--dangerously-bypass-approvals-and-sandbox', '--dangerously-bypass-approvals-and-sandbox', 'ParameterName', 'Disable all permission approvals and OS sandbox isolation')
            $completions += [System.Management.Automation.CompletionResult]::new('--yolo', '--yolo', 'ParameterName', 'Disable all permission approvals and OS sandbox isolation')
            $completions += [System.Management.Automation.CompletionResult]::new('--manual', '--manual', 'ParameterName', 'Prompt before every permissioned action')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        4 {
            $completions += [System.Management.Automation.CompletionResult]::new('--uncommitted', '--uncommitted', 'ParameterName', 'Review staged, unstaged, and untracked changes')
            $completions += [System.Management.Automation.CompletionResult]::new('--base', '--base', 'ParameterName', 'Review changes against the given base branch')
            $completions += [System.Management.Automation.CompletionResult]::new('--commit', '--commit', 'ParameterName', 'Review the changes introduced by a commit SHA')
            $completions += [System.Management.Automation.CompletionResult]::new('--title', '--title', 'ParameterName', 'Optional commit title for context')
            $completions += [System.Management.Automation.CompletionResult]::new('--format', '--format', 'ParameterName', 'Output format (`text` or `json`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--json', '--json', 'ParameterName', 'Emit JSON Lines events to stdout (shorthand for `--format json`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--color', '--color', 'ParameterName', 'Colorize terminal output (`auto`, `always`, `never`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--image', '--image', 'ParameterName', 'Image(s) to attach to the prompt (png, jpeg, webp, gif)')
            $completions += [System.Management.Automation.CompletionResult]::new('-i', '-i', 'ParameterName', 'Image(s) to attach to the prompt (png, jpeg, webp, gif)')
            $completions += [System.Management.Automation.CompletionResult]::new('--output-schema', '--output-schema', 'ParameterName', 'Path to a JSON Schema file enforcing the final response shape')
            $completions += [System.Management.Automation.CompletionResult]::new('--output-last-message', '--output-last-message', 'ParameterName', 'Write the final assistant message to a file')
            $completions += [System.Management.Automation.CompletionResult]::new('-o', '-o', 'ParameterName', 'Write the final assistant message to a file')
            $completions += [System.Management.Automation.CompletionResult]::new('--ephemeral', '--ephemeral', 'ParameterName', 'Run in memory without persisting session files to SQLite')
            $completions += [System.Management.Automation.CompletionResult]::new('--skip-git-repo-check', '--skip-git-repo-check', 'ParameterName', 'Allow running outside a git repository or trusted directory')
            $completions += [System.Management.Automation.CompletionResult]::new('--ignore-user-config', '--ignore-user-config', 'ParameterName', 'Ignore user global config files (auth and DB remain available)')
            $completions += [System.Management.Automation.CompletionResult]::new('--ignore-rules', '--ignore-rules', 'ParameterName', 'Ignore user execpolicy `.rules` files')
            $completions += [System.Management.Automation.CompletionResult]::new('--worktree', '--worktree', 'ParameterName', 'Run inside a git worktree (optional branch/worktree name)')
            $completions += [System.Management.Automation.CompletionResult]::new('--model', '--model', 'ParameterName', 'Pin the model as `provider/model`')
            $completions += [System.Management.Automation.CompletionResult]::new('-m', '-m', 'ParameterName', 'Pin the model as `provider/model`')
            $completions += [System.Management.Automation.CompletionResult]::new('--variant', '--variant', 'ParameterName', 'Reasoning variant for the model')
            $completions += [System.Management.Automation.CompletionResult]::new('--auto', '--auto', 'ParameterName', 'Approve permission asks automatically (excludes explicit deny rules)')
            $completions += [System.Management.Automation.CompletionResult]::new('--dangerously-bypass-approvals-and-sandbox', '--dangerously-bypass-approvals-and-sandbox', 'ParameterName', 'Disable all permission approvals and OS sandbox isolation')
            $completions += [System.Management.Automation.CompletionResult]::new('--yolo', '--yolo', 'ParameterName', 'Disable all permission approvals and OS sandbox isolation')
            $completions += [System.Management.Automation.CompletionResult]::new('--manual', '--manual', 'ParameterName', 'Prompt before every permissioned action')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        5 {
            $completions += [System.Management.Automation.CompletionResult]::new('resume', 'resume', 'Command', 'Resume a previous session headlessly with a prompt')
            $completions += [System.Management.Automation.CompletionResult]::new('fork', 'fork', 'Command', 'Fork a previous session and send a prompt headlessly')
            $completions += [System.Management.Automation.CompletionResult]::new('review', 'review', 'Command', 'Run a non-interactive code review')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            break
        }
        6 {
            break
        }
        7 {
            break
        }
        8 {
            break
        }
        9 {
            break
        }
        10 {
            $completions += [System.Management.Automation.CompletionResult]::new('--uncommitted', '--uncommitted', 'ParameterName', 'Review staged, unstaged, and untracked changes')
            $completions += [System.Management.Automation.CompletionResult]::new('--base', '--base', 'ParameterName', 'Review changes against the given base branch')
            $completions += [System.Management.Automation.CompletionResult]::new('--commit', '--commit', 'ParameterName', 'Review the changes introduced by a commit SHA')
            $completions += [System.Management.Automation.CompletionResult]::new('--title', '--title', 'ParameterName', 'Optional commit title for context')
            $completions += [System.Management.Automation.CompletionResult]::new('--format', '--format', 'ParameterName', 'Output format (`text` or `json`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--json', '--json', 'ParameterName', 'Emit JSON Lines events to stdout (shorthand for `--format json`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--color', '--color', 'ParameterName', 'Colorize terminal output (`auto`, `always`, `never`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--output-last-message', '--output-last-message', 'ParameterName', 'Write the final review output to a file')
            $completions += [System.Management.Automation.CompletionResult]::new('-o', '-o', 'ParameterName', 'Write the final review output to a file')
            $completions += [System.Management.Automation.CompletionResult]::new('--ephemeral', '--ephemeral', 'ParameterName', 'Run in memory without persisting session files to SQLite')
            $completions += [System.Management.Automation.CompletionResult]::new('--model', '--model', 'ParameterName', 'Pin the model as `provider/model`')
            $completions += [System.Management.Automation.CompletionResult]::new('-m', '-m', 'ParameterName', 'Pin the model as `provider/model`')
            $completions += [System.Management.Automation.CompletionResult]::new('--variant', '--variant', 'ParameterName', 'Reasoning variant for the model')
            $completions += [System.Management.Automation.CompletionResult]::new('--auto', '--auto', 'ParameterName', 'Approve permission asks automatically (excludes explicit deny rules)')
            $completions += [System.Management.Automation.CompletionResult]::new('--dangerously-bypass-approvals-and-sandbox', '--dangerously-bypass-approvals-and-sandbox', 'ParameterName', 'Disable all permission approvals and OS sandbox isolation')
            $completions += [System.Management.Automation.CompletionResult]::new('--yolo', '--yolo', 'ParameterName', 'Disable all permission approvals and OS sandbox isolation')
            $completions += [System.Management.Automation.CompletionResult]::new('--manual', '--manual', 'ParameterName', 'Prompt before every permissioned action')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        11 {
            $completions += [System.Management.Automation.CompletionResult]::new('--last', '--last', 'ParameterName', 'Select the most recent session without opening the picker')
            $completions += [System.Management.Automation.CompletionResult]::new('--all', '--all', 'ParameterName', 'Include sessions across all projects')
            $completions += [System.Management.Automation.CompletionResult]::new('--include-non-interactive', '--include-non-interactive', 'ParameterName', 'Include non-interactive and subagent sessions')
            $completions += [System.Management.Automation.CompletionResult]::new('--model', '--model', 'ParameterName', 'Pin the model as `provider/model`')
            $completions += [System.Management.Automation.CompletionResult]::new('-m', '-m', 'ParameterName', 'Pin the model as `provider/model`')
            $completions += [System.Management.Automation.CompletionResult]::new('--variant', '--variant', 'ParameterName', 'Reasoning variant for the model')
            $completions += [System.Management.Automation.CompletionResult]::new('--image', '--image', 'ParameterName', 'Image(s) to attach to the initial prompt (png, jpeg, webp, gif)')
            $completions += [System.Management.Automation.CompletionResult]::new('-i', '-i', 'ParameterName', 'Image(s) to attach to the initial prompt (png, jpeg, webp, gif)')
            $completions += [System.Management.Automation.CompletionResult]::new('--auto', '--auto', 'ParameterName', 'Approve permission asks automatically')
            $completions += [System.Management.Automation.CompletionResult]::new('--dangerously-bypass-approvals-and-sandbox', '--dangerously-bypass-approvals-and-sandbox', 'ParameterName', 'Disable all permission approvals and OS sandbox isolation')
            $completions += [System.Management.Automation.CompletionResult]::new('--yolo', '--yolo', 'ParameterName', 'Disable all permission approvals and OS sandbox isolation')
            $completions += [System.Management.Automation.CompletionResult]::new('--manual', '--manual', 'ParameterName', 'Prompt before every permissioned action')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        12 {
            $completions += [System.Management.Automation.CompletionResult]::new('--last', '--last', 'ParameterName', 'Select the most recent session without opening the picker')
            $completions += [System.Management.Automation.CompletionResult]::new('--all', '--all', 'ParameterName', 'Include sessions across all projects')
            $completions += [System.Management.Automation.CompletionResult]::new('--include-non-interactive', '--include-non-interactive', 'ParameterName', 'Include non-interactive and subagent sessions')
            $completions += [System.Management.Automation.CompletionResult]::new('--model', '--model', 'ParameterName', 'Pin the model as `provider/model`')
            $completions += [System.Management.Automation.CompletionResult]::new('-m', '-m', 'ParameterName', 'Pin the model as `provider/model`')
            $completions += [System.Management.Automation.CompletionResult]::new('--variant', '--variant', 'ParameterName', 'Reasoning variant for the model')
            $completions += [System.Management.Automation.CompletionResult]::new('--image', '--image', 'ParameterName', 'Image(s) to attach to the initial prompt (png, jpeg, webp, gif)')
            $completions += [System.Management.Automation.CompletionResult]::new('-i', '-i', 'ParameterName', 'Image(s) to attach to the initial prompt (png, jpeg, webp, gif)')
            $completions += [System.Management.Automation.CompletionResult]::new('--auto', '--auto', 'ParameterName', 'Approve permission asks automatically')
            $completions += [System.Management.Automation.CompletionResult]::new('--dangerously-bypass-approvals-and-sandbox', '--dangerously-bypass-approvals-and-sandbox', 'ParameterName', 'Disable all permission approvals and OS sandbox isolation')
            $completions += [System.Management.Automation.CompletionResult]::new('--yolo', '--yolo', 'ParameterName', 'Disable all permission approvals and OS sandbox isolation')
            $completions += [System.Management.Automation.CompletionResult]::new('--manual', '--manual', 'ParameterName', 'Prompt before every permissioned action')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        13 {
            $completions += [System.Management.Automation.CompletionResult]::new('--check', '--check', 'ParameterName', 'Check whether the diff applies cleanly without modifying files')
            $completions += [System.Management.Automation.CompletionResult]::new('--3way', '--3way', 'ParameterName', 'Allow 3-way merge when applying conflicting hunks')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        14 {
            $completions += [System.Management.Automation.CompletionResult]::new('status', 'status', 'Command', 'Show current authentication status')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            $completions += [System.Management.Automation.CompletionResult]::new('--with-api-key', '--with-api-key', 'ParameterName', 'Read API key from stdin when piped, or prompt masked on a TTY')
            $completions += [System.Management.Automation.CompletionResult]::new('--device-auth', '--device-auth', 'ParameterName', 'Use OAuth device-code authorization flow when supported')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        15 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        16 {
            $completions += [System.Management.Automation.CompletionResult]::new('status', 'status', 'Command', 'Show current authentication status')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            break
        }
        17 {
            break
        }
        18 {
            break
        }
        19 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        20 {
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'List known feature toggles and their effective state')
            $completions += [System.Management.Automation.CompletionResult]::new('enable', 'enable', 'Command', 'Enable a feature toggle in config')
            $completions += [System.Management.Automation.CompletionResult]::new('disable', 'disable', 'Command', 'Disable a feature toggle in config')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        21 {
            $completions += [System.Management.Automation.CompletionResult]::new('--json', '--json', 'ParameterName', '--json')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        22 {
            $completions += [System.Management.Automation.CompletionResult]::new('--project', '--project', 'ParameterName', 'Update project config instead of global user config')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        23 {
            $completions += [System.Management.Automation.CompletionResult]::new('--project', '--project', 'ParameterName', 'Update project config instead of global user config')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        24 {
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'List known feature toggles and their effective state')
            $completions += [System.Management.Automation.CompletionResult]::new('enable', 'enable', 'Command', 'Enable a feature toggle in config')
            $completions += [System.Management.Automation.CompletionResult]::new('disable', 'disable', 'Command', 'Disable a feature toggle in config')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            break
        }
        25 {
            break
        }
        26 {
            break
        }
        27 {
            break
        }
        28 {
            break
        }
        29 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        30 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        31 {
            $completions += [System.Management.Automation.CompletionResult]::new('--yes', '--yes', 'ParameterName', 'Skip interactive confirmation')
            $completions += [System.Management.Automation.CompletionResult]::new('-y', '-y', 'ParameterName', 'Skip interactive confirmation')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        32 {
            $completions += [System.Management.Automation.CompletionResult]::new('--json', '--json', 'ParameterName', '--json')
            $completions += [System.Management.Automation.CompletionResult]::new('--summary', '--summary', 'ParameterName', '--summary')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        33 {
            $completions += [System.Management.Automation.CompletionResult]::new('--mode', '--mode', 'ParameterName', 'Sandbox posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--network', '--network', 'ParameterName', 'Network posture: deny or allow')
            $completions += [System.Management.Automation.CompletionResult]::new('--print-profile', '--print-profile', 'ParameterName', 'Print the generated sandbox policy instead of executing')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        34 {
            $completions += [System.Management.Automation.CompletionResult]::new('--bin-name', '--bin-name', 'ParameterName', 'Binary name(s) to register completions for (defaults to `freedas`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        35 {
            $completions += [System.Management.Automation.CompletionResult]::new('--target', '--target', 'ParameterName', '--target')
            $completions += [System.Management.Automation.CompletionResult]::new('--json', '--json', 'ParameterName', '--json')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        36 {
            $completions += [System.Management.Automation.CompletionResult]::new('check', 'check', 'Command', 'Check how loaded `.rules` evaluate a command')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        37 {
            $completions += [System.Management.Automation.CompletionResult]::new('--rules', '--rules', 'ParameterName', 'Additional `.rules` file(s) to evaluate (repeatable; skips default project/user rules if supplied)')
            $completions += [System.Management.Automation.CompletionResult]::new('-r', '-r', 'ParameterName', 'Additional `.rules` file(s) to evaluate (repeatable; skips default project/user rules if supplied)')
            $completions += [System.Management.Automation.CompletionResult]::new('--json', '--json', 'ParameterName', '--json')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        38 {
            $completions += [System.Management.Automation.CompletionResult]::new('check', 'check', 'Command', 'Check how loaded `.rules` evaluate a command')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            break
        }
        39 {
            break
        }
        40 {
            break
        }
        41 {
            $completions += [System.Management.Automation.CompletionResult]::new('--continue', '--continue', 'ParameterName', 'Continue the most recent root session on the server')
            $completions += [System.Management.Automation.CompletionResult]::new('-c', '-c', 'ParameterName', 'Continue the most recent root session on the server')
            $completions += [System.Management.Automation.CompletionResult]::new('--session', '--session', 'ParameterName', 'Filter events to a specific session ID on the server')
            $completions += [System.Management.Automation.CompletionResult]::new('-S', '-S', 'ParameterName', 'Filter events to a specific session ID on the server')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        42 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        43 {
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'List saved sessions for the current project')
            $completions += [System.Management.Automation.CompletionResult]::new('delete', 'delete', 'Command', 'Permanently delete a session by ID')
            $completions += [System.Management.Automation.CompletionResult]::new('archive', 'archive', 'Command', 'Archive a session by ID')
            $completions += [System.Management.Automation.CompletionResult]::new('unarchive', 'unarchive', 'Command', 'Unarchive a session by ID')
            $completions += [System.Management.Automation.CompletionResult]::new('fork', 'fork', 'Command', 'Fork an existing session into a new session')
            $completions += [System.Management.Automation.CompletionResult]::new('rename', 'rename', 'Command', 'Rename a session''s title')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        44 {
            $completions += [System.Management.Automation.CompletionResult]::new('--all', '--all', 'ParameterName', 'Include archived sessions')
            $completions += [System.Management.Automation.CompletionResult]::new('--archived', '--archived', 'ParameterName', 'Show only archived sessions')
            $completions += [System.Management.Automation.CompletionResult]::new('--json', '--json', 'ParameterName', 'Emit sessions as JSON')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        45 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        46 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        47 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        48 {
            $completions += [System.Management.Automation.CompletionResult]::new('--at', '--at', 'ParameterName', 'Optional message ID to fork at')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        49 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        50 {
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'List saved sessions for the current project')
            $completions += [System.Management.Automation.CompletionResult]::new('delete', 'delete', 'Command', 'Permanently delete a session by ID')
            $completions += [System.Management.Automation.CompletionResult]::new('archive', 'archive', 'Command', 'Archive a session by ID')
            $completions += [System.Management.Automation.CompletionResult]::new('unarchive', 'unarchive', 'Command', 'Unarchive a session by ID')
            $completions += [System.Management.Automation.CompletionResult]::new('fork', 'fork', 'Command', 'Fork an existing session into a new session')
            $completions += [System.Management.Automation.CompletionResult]::new('rename', 'rename', 'Command', 'Rename a session''s title')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            break
        }
        51 {
            break
        }
        52 {
            break
        }
        53 {
            break
        }
        54 {
            break
        }
        55 {
            break
        }
        56 {
            break
        }
        57 {
            break
        }
        58 {
            $completions += [System.Management.Automation.CompletionResult]::new('--unsanitized', '--unsanitized', 'ParameterName', 'Disable secret/home-path redaction (raw backup; default sanitizes)')
            $completions += [System.Management.Automation.CompletionResult]::new('--output', '--output', 'ParameterName', '--output')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        59 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        60 {
            $completions += [System.Management.Automation.CompletionResult]::new('--days', '--days', 'ParameterName', 'Filter to usage within the last N days')
            $completions += [System.Management.Automation.CompletionResult]::new('--tools', '--tools', 'ParameterName', 'List tool call counts and cumulative duration')
            $completions += [System.Management.Automation.CompletionResult]::new('--models', '--models', 'ParameterName', 'Group by recorded model with 6-decimal cost')
            $completions += [System.Management.Automation.CompletionResult]::new('--project', '--project', 'ParameterName', 'Filter to one project path or directory')
            $completions += [System.Management.Automation.CompletionResult]::new('--quota', '--quota', 'ParameterName', 'Show rolling 5h and 7d quota windows and configured caps')
            $completions += [System.Management.Automation.CompletionResult]::new('--json', '--json', 'ParameterName', 'Emit machine-readable JSON output')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        61 {
            $completions += [System.Management.Automation.CompletionResult]::new('--json', '--json', 'ParameterName', '--json')
            $completions += [System.Management.Automation.CompletionResult]::new('--dir', '--dir', 'ParameterName', '--dir')
            $completions += [System.Management.Automation.CompletionResult]::new('--memory', '--memory', 'ParameterName', '--memory')
            $completions += [System.Management.Automation.CompletionResult]::new('--global', '--global', 'ParameterName', 'Store imported memories globally (user scope) instead of the current project')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        62 {
            $completions += [System.Management.Automation.CompletionResult]::new('create', 'create', 'Command', 'create')
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'list')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        63 {
            $completions += [System.Management.Automation.CompletionResult]::new('--global', '--global', 'ParameterName', '--global')
            $completions += [System.Management.Automation.CompletionResult]::new('--id', '--id', 'ParameterName', '--id')
            $completions += [System.Management.Automation.CompletionResult]::new('--description', '--description', 'ParameterName', '--description')
            $completions += [System.Management.Automation.CompletionResult]::new('--mode', '--mode', 'ParameterName', '--mode')
            $completions += [System.Management.Automation.CompletionResult]::new('--model', '--model', 'ParameterName', '--model')
            $completions += [System.Management.Automation.CompletionResult]::new('--permission', '--permission', 'ParameterName', 'Extra rule as `action:resource=effect` (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        64 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        65 {
            $completions += [System.Management.Automation.CompletionResult]::new('create', 'create', 'Command', 'create')
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'list')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            break
        }
        66 {
            break
        }
        67 {
            break
        }
        68 {
            break
        }
        69 {
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'list')
            $completions += [System.Management.Automation.CompletionResult]::new('push', 'push', 'Command', 'push')
            $completions += [System.Management.Automation.CompletionResult]::new('pull', 'pull', 'Command', 'pull')
            $completions += [System.Management.Automation.CompletionResult]::new('forget', 'forget', 'Command', 'forget')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        70 {
            $completions += [System.Management.Automation.CompletionResult]::new('--local', '--local', 'ParameterName', '--local')
            $completions += [System.Management.Automation.CompletionResult]::new('--auto', '--auto', 'ParameterName', '--auto')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        71 {
            $completions += [System.Management.Automation.CompletionResult]::new('--dir', '--dir', 'ParameterName', '--dir')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        72 {
            $completions += [System.Management.Automation.CompletionResult]::new('--global', '--global', 'ParameterName', '--global')
            $completions += [System.Management.Automation.CompletionResult]::new('--force', '--force', 'ParameterName', '--force')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        73 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        74 {
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'list')
            $completions += [System.Management.Automation.CompletionResult]::new('push', 'push', 'Command', 'push')
            $completions += [System.Management.Automation.CompletionResult]::new('pull', 'pull', 'Command', 'pull')
            $completions += [System.Management.Automation.CompletionResult]::new('forget', 'forget', 'Command', 'forget')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            break
        }
        75 {
            break
        }
        76 {
            break
        }
        77 {
            break
        }
        78 {
            break
        }
        79 {
            break
        }
        80 {
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'List configured MCP servers')
            $completions += [System.Management.Automation.CompletionResult]::new('get', 'get', 'Command', 'Show details for one configured MCP server')
            $completions += [System.Management.Automation.CompletionResult]::new('add', 'add', 'Command', 'Add an MCP server entry to config')
            $completions += [System.Management.Automation.CompletionResult]::new('remove', 'remove', 'Command', 'Remove an MCP server entry from config')
            $completions += [System.Management.Automation.CompletionResult]::new('auth', 'auth', 'Command', 'Authenticate with an MCP server')
            $completions += [System.Management.Automation.CompletionResult]::new('login', 'login', 'Command', 'Authenticate with an MCP server')
            $completions += [System.Management.Automation.CompletionResult]::new('logout', 'logout', 'Command', 'Remove stored credentials for an MCP server')
            $completions += [System.Management.Automation.CompletionResult]::new('debug', 'debug', 'Command', 'Connect to an MCP server and list its tools and prompts')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        81 {
            $completions += [System.Management.Automation.CompletionResult]::new('--json', '--json', 'ParameterName', '--json')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        82 {
            $completions += [System.Management.Automation.CompletionResult]::new('--json', '--json', 'ParameterName', '--json')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        83 {
            $completions += [System.Management.Automation.CompletionResult]::new('--url', '--url', 'ParameterName', '--url')
            $completions += [System.Management.Automation.CompletionResult]::new('--env', '--env', 'ParameterName', 'Environment variables for stdio servers (`KEY=VAL`, repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--bearer-token-env-var', '--bearer-token-env-var', 'ParameterName', 'Env var holding a bearer token for HTTP servers')
            $completions += [System.Management.Automation.CompletionResult]::new('--global', '--global', 'ParameterName', 'Write to user global config instead of project config')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        84 {
            $completions += [System.Management.Automation.CompletionResult]::new('--global', '--global', 'ParameterName', 'Remove from user global config instead of project config')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        85 {
            $completions += [System.Management.Automation.CompletionResult]::new('--oauth-client-id', '--oauth-client-id', 'ParameterName', '--oauth-client-id')
            $completions += [System.Management.Automation.CompletionResult]::new('--oauth-client-secret', '--oauth-client-secret', 'ParameterName', '--oauth-client-secret')
            $completions += [System.Management.Automation.CompletionResult]::new('--scopes', '--scopes', 'ParameterName', '--scopes')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-browser', '--no-browser', 'ParameterName', '--no-browser')
            $completions += [System.Management.Automation.CompletionResult]::new('--device-auth', '--device-auth', 'ParameterName', '--device-auth')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        86 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        87 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        88 {
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'List configured MCP servers')
            $completions += [System.Management.Automation.CompletionResult]::new('get', 'get', 'Command', 'Show details for one configured MCP server')
            $completions += [System.Management.Automation.CompletionResult]::new('add', 'add', 'Command', 'Add an MCP server entry to config')
            $completions += [System.Management.Automation.CompletionResult]::new('remove', 'remove', 'Command', 'Remove an MCP server entry from config')
            $completions += [System.Management.Automation.CompletionResult]::new('auth', 'auth', 'Command', 'Authenticate with an MCP server')
            $completions += [System.Management.Automation.CompletionResult]::new('logout', 'logout', 'Command', 'Remove stored credentials for an MCP server')
            $completions += [System.Management.Automation.CompletionResult]::new('debug', 'debug', 'Command', 'Connect to an MCP server and list its tools and prompts')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            break
        }
        89 {
            break
        }
        90 {
            break
        }
        91 {
            break
        }
        92 {
            break
        }
        93 {
            break
        }
        94 {
            break
        }
        95 {
            break
        }
        96 {
            break
        }
        97 {
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'list')
            $completions += [System.Management.Automation.CompletionResult]::new('remove', 'remove', 'Command', 'remove')
            $completions += [System.Management.Automation.CompletionResult]::new('update', 'update', 'Command', 'update')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            $completions += [System.Management.Automation.CompletionResult]::new('--global', '--global', 'ParameterName', '--global')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        98 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        99 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        100 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        101 {
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'list')
            $completions += [System.Management.Automation.CompletionResult]::new('remove', 'remove', 'Command', 'remove')
            $completions += [System.Management.Automation.CompletionResult]::new('update', 'update', 'Command', 'update')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            break
        }
        102 {
            break
        }
        103 {
            break
        }
        104 {
            break
        }
        105 {
            break
        }
        106 {
            $completions += [System.Management.Automation.CompletionResult]::new('--json', '--json', 'ParameterName', '--json')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        107 {
            $completions += [System.Management.Automation.CompletionResult]::new('login', 'login', 'Command', 'login')
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'list')
            $completions += [System.Management.Automation.CompletionResult]::new('logout', 'logout', 'Command', 'logout')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        108 {
            $completions += [System.Management.Automation.CompletionResult]::new('--with-api-key', '--with-api-key', 'ParameterName', 'Read API key from stdin when piped, or prompt masked on a TTY')
            $completions += [System.Management.Automation.CompletionResult]::new('--device-auth', '--device-auth', 'ParameterName', 'Use OAuth device-code authorization flow when supported')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        109 {
            $completions += [System.Management.Automation.CompletionResult]::new('--json', '--json', 'ParameterName', '--json')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        110 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        111 {
            $completions += [System.Management.Automation.CompletionResult]::new('login', 'login', 'Command', 'login')
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'list')
            $completions += [System.Management.Automation.CompletionResult]::new('logout', 'logout', 'Command', 'logout')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            break
        }
        112 {
            break
        }
        113 {
            break
        }
        114 {
            break
        }
        115 {
            break
        }
        116 {
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'list')
            $completions += [System.Management.Automation.CompletionResult]::new('use', 'use', 'Command', 'use')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        117 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        118 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        119 {
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'list')
            $completions += [System.Management.Automation.CompletionResult]::new('use', 'use', 'Command', 'use')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            break
        }
        120 {
            break
        }
        121 {
            break
        }
        122 {
            break
        }
        123 {
            $completions += [System.Management.Automation.CompletionResult]::new('--port', '--port', 'ParameterName', '--port')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        124 {
            $completions += [System.Management.Automation.CompletionResult]::new('--port', '--port', 'ParameterName', '--port')
            $completions += [System.Management.Automation.CompletionResult]::new('--hostname', '--hostname', 'ParameterName', '--hostname')
            $completions += [System.Management.Automation.CompletionResult]::new('--cors', '--cors', 'ParameterName', '--cors')
            $completions += [System.Management.Automation.CompletionResult]::new('--allow-remote', '--allow-remote', 'ParameterName', 'Bind a non-loopback address. Requires FREEDAS_SERVER_TOKEN')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        125 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        126 {
            $completions += [System.Management.Automation.CompletionResult]::new('start', 'start', 'Command', 'start')
            $completions += [System.Management.Automation.CompletionResult]::new('stop', 'stop', 'Command', 'stop')
            $completions += [System.Management.Automation.CompletionResult]::new('share', 'share', 'Command', 'share')
            $completions += [System.Management.Automation.CompletionResult]::new('unshare', 'unshare', 'Command', 'unshare')
            $completions += [System.Management.Automation.CompletionResult]::new('status', 'status', 'Command', 'status')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        127 {
            $completions += [System.Management.Automation.CompletionResult]::new('--foreground', '--foreground', 'ParameterName', '--foreground')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        128 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        129 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        130 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        131 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        132 {
            $completions += [System.Management.Automation.CompletionResult]::new('start', 'start', 'Command', 'start')
            $completions += [System.Management.Automation.CompletionResult]::new('stop', 'stop', 'Command', 'stop')
            $completions += [System.Management.Automation.CompletionResult]::new('share', 'share', 'Command', 'share')
            $completions += [System.Management.Automation.CompletionResult]::new('unshare', 'unshare', 'Command', 'unshare')
            $completions += [System.Management.Automation.CompletionResult]::new('status', 'status', 'Command', 'status')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            break
        }
        133 {
            break
        }
        134 {
            break
        }
        135 {
            break
        }
        136 {
            break
        }
        137 {
            break
        }
        138 {
            break
        }
        139 {
            $completions += [System.Management.Automation.CompletionResult]::new('explain', 'explain', 'Command', 'explain')
            $completions += [System.Management.Automation.CompletionResult]::new('stats', 'stats', 'Command', 'stats')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        140 {
            $completions += [System.Management.Automation.CompletionResult]::new('--last', '--last', 'ParameterName', '--last')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        141 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        142 {
            $completions += [System.Management.Automation.CompletionResult]::new('explain', 'explain', 'Command', 'explain')
            $completions += [System.Management.Automation.CompletionResult]::new('stats', 'stats', 'Command', 'stats')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            break
        }
        143 {
            break
        }
        144 {
            break
        }
        145 {
            break
        }
        146 {
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'list')
            $completions += [System.Management.Automation.CompletionResult]::new('show', 'show', 'Command', 'show')
            $completions += [System.Management.Automation.CompletionResult]::new('forget', 'forget', 'Command', 'forget')
            $completions += [System.Management.Automation.CompletionResult]::new('export', 'export', 'Command', 'export')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        147 {
            $completions += [System.Management.Automation.CompletionResult]::new('--global', '--global', 'ParameterName', 'Include every project''s memories, not just this project''s')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        148 {
            $completions += [System.Management.Automation.CompletionResult]::new('--global', '--global', 'ParameterName', '--global')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        149 {
            $completions += [System.Management.Automation.CompletionResult]::new('--global', '--global', 'ParameterName', '--global')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        150 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        151 {
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'list')
            $completions += [System.Management.Automation.CompletionResult]::new('show', 'show', 'Command', 'show')
            $completions += [System.Management.Automation.CompletionResult]::new('forget', 'forget', 'Command', 'forget')
            $completions += [System.Management.Automation.CompletionResult]::new('export', 'export', 'Command', 'export')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            break
        }
        152 {
            break
        }
        153 {
            break
        }
        154 {
            break
        }
        155 {
            break
        }
        156 {
            break
        }
        157 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        158 {
            $completions += [System.Management.Automation.CompletionResult]::new('run', 'run', 'Command', 'run')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        159 {
            $completions += [System.Management.Automation.CompletionResult]::new('--suite', '--suite', 'ParameterName', '--suite')
            $completions += [System.Management.Automation.CompletionResult]::new('--repeat', '--repeat', 'ParameterName', '--repeat')
            $completions += [System.Management.Automation.CompletionResult]::new('--router', '--router', 'ParameterName', '--router')
            $completions += [System.Management.Automation.CompletionResult]::new('--model', '--model', 'ParameterName', '--model')
            $completions += [System.Management.Automation.CompletionResult]::new('--json', '--json', 'ParameterName', '--json')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        160 {
            $completions += [System.Management.Automation.CompletionResult]::new('run', 'run', 'Command', 'run')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            break
        }
        161 {
            break
        }
        162 {
            break
        }
        163 {
            $completions += [System.Management.Automation.CompletionResult]::new('paths', 'paths', 'ParameterValue', 'paths')
            $completions += [System.Management.Automation.CompletionResult]::new('config', 'config', 'ParameterValue', 'config')
            $completions += [System.Management.Automation.CompletionResult]::new('prompt', 'prompt', 'ParameterValue', 'prompt')
            $completions += [System.Management.Automation.CompletionResult]::new('layers', 'layers', 'ParameterValue', 'layers')
            $completions += [System.Management.Automation.CompletionResult]::new('db', 'db', 'ParameterValue', 'db')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        164 {
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        165 {
            $completions += [System.Management.Automation.CompletionResult]::new('--keep-config', '--keep-config', 'ParameterName', '--keep-config')
            $completions += [System.Management.Automation.CompletionResult]::new('--keep-data', '--keep-data', 'ParameterName', '--keep-data')
            $completions += [System.Management.Automation.CompletionResult]::new('--yes', '--yes', 'ParameterName', 'Delete without the interactive confirmation')
            $completions += [System.Management.Automation.CompletionResult]::new('--cd', '--cd', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('-C', '-C', 'ParameterName', 'Working directory override')
            $completions += [System.Management.Automation.CompletionResult]::new('--profile', '--profile', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('-p', '-p', 'ParameterName', 'Named configuration profile from freedas.jsonc')
            $completions += [System.Management.Automation.CompletionResult]::new('--config', '--config', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--set', '--set', 'ParameterName', 'Inline config override as `key=value` (repeatable, dot-separated paths)')
            $completions += [System.Management.Automation.CompletionResult]::new('--sandbox', '--sandbox', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('-s', '-s', 'ParameterName', 'Sandbox filesystem posture: read-only, workspace-write, or full-access')
            $completions += [System.Management.Automation.CompletionResult]::new('--add-dir', '--add-dir', 'ParameterName', 'Extra writable directory for the sandbox (repeatable)')
            $completions += [System.Management.Automation.CompletionResult]::new('--full-auto', '--full-auto', 'ParameterName', 'Convenience alias for `--auto --sandbox workspace-write`')
            $completions += [System.Management.Automation.CompletionResult]::new('--no-alt-screen', '--no-alt-screen', 'ParameterName', 'Disable alternate screen buffer in the TUI (inline viewport)')
            $completions += [System.Management.Automation.CompletionResult]::new('--oss', '--oss', 'ParameterName', 'Use a local open-weight model server (Ollama or LM Studio)')
            $completions += [System.Management.Automation.CompletionResult]::new('--local-provider', '--local-provider', 'ParameterName', 'Select local open-weight provider (`ollama` or `lmstudio`)')
            $completions += [System.Management.Automation.CompletionResult]::new('--strict-config', '--strict-config', 'ParameterName', 'Fail when config files or overrides contain unknown keys')
            $completions += [System.Management.Automation.CompletionResult]::new('--agent', '--agent', 'ParameterName', 'Primary agent for the session')
            $completions += [System.Management.Automation.CompletionResult]::new('--help', '--help', 'ParameterName', 'Print help')
            $completions += [System.Management.Automation.CompletionResult]::new('-h', '-h', 'ParameterName', 'Print help')
            break
        }
        166 {
            $completions += [System.Management.Automation.CompletionResult]::new('run', 'run', 'Command', 'Run one task headlessly')
            $completions += [System.Management.Automation.CompletionResult]::new('review', 'review', 'Command', 'Run a non-interactive code review against uncommitted changes, a branch, or a commit')
            $completions += [System.Management.Automation.CompletionResult]::new('resume', 'resume', 'Command', 'Resume a previous interactive session')
            $completions += [System.Management.Automation.CompletionResult]::new('fork', 'fork', 'Command', 'Fork a previous session and open it interactively')
            $completions += [System.Management.Automation.CompletionResult]::new('apply', 'apply', 'Command', 'Apply the latest diff from a session to the working tree')
            $completions += [System.Management.Automation.CompletionResult]::new('login', 'login', 'Command', 'Authenticate with a provider or check login status')
            $completions += [System.Management.Automation.CompletionResult]::new('logout', 'logout', 'Command', 'Remove stored provider credentials')
            $completions += [System.Management.Automation.CompletionResult]::new('features', 'features', 'Command', 'Inspect or toggle configuration feature flags')
            $completions += [System.Management.Automation.CompletionResult]::new('archive', 'archive', 'Command', 'Archive a saved session by ID')
            $completions += [System.Management.Automation.CompletionResult]::new('unarchive', 'unarchive', 'Command', 'Unarchive a saved session by ID')
            $completions += [System.Management.Automation.CompletionResult]::new('delete', 'delete', 'Command', 'Delete a saved session by ID')
            $completions += [System.Management.Automation.CompletionResult]::new('doctor', 'doctor', 'Command', 'Diagnose local installation, config, credentials, sandbox, and storage health')
            $completions += [System.Management.Automation.CompletionResult]::new('sandbox', 'sandbox', 'Command', 'Run a command inside Freedas''s OS sandbox')
            $completions += [System.Management.Automation.CompletionResult]::new('completion', 'completion', 'Command', 'Generate shell completion scripts (bash, zsh, fish, powershell, elvish)')
            $completions += [System.Management.Automation.CompletionResult]::new('hooks', 'hooks', 'Command', 'Inspect or test lifecycle hooks (`hooks.json`)')
            $completions += [System.Management.Automation.CompletionResult]::new('execpolicy', 'execpolicy', 'Command', 'Evaluate prefix execution policy rules (`.rules`)')
            $completions += [System.Management.Automation.CompletionResult]::new('attach', 'attach', 'Command', 'Stream live events from a running server')
            $completions += [System.Management.Automation.CompletionResult]::new('pr', 'pr', 'Command', 'Check out a pull request and start')
            $completions += [System.Management.Automation.CompletionResult]::new('session', 'session', 'Command', 'Session management')
            $completions += [System.Management.Automation.CompletionResult]::new('export', 'export', 'Command', 'Export a session as JSON')
            $completions += [System.Management.Automation.CompletionResult]::new('import', 'import', 'Command', 'Import a session JSON file')
            $completions += [System.Management.Automation.CompletionResult]::new('stats', 'stats', 'Command', 'Token and cost statistics')
            $completions += [System.Management.Automation.CompletionResult]::new('sync', 'sync', 'Command', 'Preview or apply import of instruction/skill files')
            $completions += [System.Management.Automation.CompletionResult]::new('agent', 'agent', 'Command', 'Agent management')
            $completions += [System.Management.Automation.CompletionResult]::new('skill', 'skill', 'Command', 'Skill registry')
            $completions += [System.Management.Automation.CompletionResult]::new('mcp', 'mcp', 'Command', 'MCP server management')
            $completions += [System.Management.Automation.CompletionResult]::new('plugin', 'plugin', 'Command', 'Plugins')
            $completions += [System.Management.Automation.CompletionResult]::new('models', 'models', 'Command', 'List models')
            $completions += [System.Management.Automation.CompletionResult]::new('providers', 'providers', 'Command', 'Provider credentials')
            $completions += [System.Management.Automation.CompletionResult]::new('workspace', 'workspace', 'Command', 'Workspace selection')
            $completions += [System.Management.Automation.CompletionResult]::new('web', 'web', 'Command', 'Start the local web interface')
            $completions += [System.Management.Automation.CompletionResult]::new('serve', 'serve', 'Command', 'Start the headless server')
            $completions += [System.Management.Automation.CompletionResult]::new('acp', 'acp', 'Command', 'Agent Client Protocol server over stdio')
            $completions += [System.Management.Automation.CompletionResult]::new('relay', 'relay', 'Command', 'Remote control relay')
            $completions += [System.Management.Automation.CompletionResult]::new('router', 'router', 'Command', 'Router diagnostics')
            $completions += [System.Management.Automation.CompletionResult]::new('memory', 'memory', 'Command', 'Memory management')
            $completions += [System.Management.Automation.CompletionResult]::new('rules', 'rules', 'Command', 'Print instructions for external coding agents invoking freedas')
            $completions += [System.Management.Automation.CompletionResult]::new('bench', 'bench', 'Command', 'Benchmark harness')
            $completions += [System.Management.Automation.CompletionResult]::new('debug', 'debug', 'Command', 'Print data/config/state paths, config layers, or prompt preview')
            $completions += [System.Management.Automation.CompletionResult]::new('upgrade', 'upgrade', 'Command', 'Upgrade to the latest version')
            $completions += [System.Management.Automation.CompletionResult]::new('uninstall', 'uninstall', 'Command', 'Uninstall')
            $completions += [System.Management.Automation.CompletionResult]::new('help', 'help', 'Command', 'Print this message or the help of the given subcommand(s)')
            break
        }
        167 {
            $completions += [System.Management.Automation.CompletionResult]::new('resume', 'resume', 'Command', 'Resume a previous session headlessly with a prompt')
            $completions += [System.Management.Automation.CompletionResult]::new('fork', 'fork', 'Command', 'Fork a previous session and send a prompt headlessly')
            $completions += [System.Management.Automation.CompletionResult]::new('review', 'review', 'Command', 'Run a non-interactive code review')
            break
        }
        168 {
            break
        }
        169 {
            break
        }
        170 {
            break
        }
        171 {
            break
        }
        172 {
            break
        }
        173 {
            break
        }
        174 {
            break
        }
        175 {
            $completions += [System.Management.Automation.CompletionResult]::new('status', 'status', 'Command', 'Show current authentication status')
            break
        }
        176 {
            break
        }
        177 {
            break
        }
        178 {
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'List known feature toggles and their effective state')
            $completions += [System.Management.Automation.CompletionResult]::new('enable', 'enable', 'Command', 'Enable a feature toggle in config')
            $completions += [System.Management.Automation.CompletionResult]::new('disable', 'disable', 'Command', 'Disable a feature toggle in config')
            break
        }
        179 {
            break
        }
        180 {
            break
        }
        181 {
            break
        }
        182 {
            break
        }
        183 {
            break
        }
        184 {
            break
        }
        185 {
            break
        }
        186 {
            break
        }
        187 {
            break
        }
        188 {
            break
        }
        189 {
            $completions += [System.Management.Automation.CompletionResult]::new('check', 'check', 'Command', 'Check how loaded `.rules` evaluate a command')
            break
        }
        190 {
            break
        }
        191 {
            break
        }
        192 {
            break
        }
        193 {
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'List saved sessions for the current project')
            $completions += [System.Management.Automation.CompletionResult]::new('delete', 'delete', 'Command', 'Permanently delete a session by ID')
            $completions += [System.Management.Automation.CompletionResult]::new('archive', 'archive', 'Command', 'Archive a session by ID')
            $completions += [System.Management.Automation.CompletionResult]::new('unarchive', 'unarchive', 'Command', 'Unarchive a session by ID')
            $completions += [System.Management.Automation.CompletionResult]::new('fork', 'fork', 'Command', 'Fork an existing session into a new session')
            $completions += [System.Management.Automation.CompletionResult]::new('rename', 'rename', 'Command', 'Rename a session''s title')
            break
        }
        194 {
            break
        }
        195 {
            break
        }
        196 {
            break
        }
        197 {
            break
        }
        198 {
            break
        }
        199 {
            break
        }
        200 {
            break
        }
        201 {
            break
        }
        202 {
            break
        }
        203 {
            break
        }
        204 {
            $completions += [System.Management.Automation.CompletionResult]::new('create', 'create', 'Command', 'create')
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'list')
            break
        }
        205 {
            break
        }
        206 {
            break
        }
        207 {
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'list')
            $completions += [System.Management.Automation.CompletionResult]::new('push', 'push', 'Command', 'push')
            $completions += [System.Management.Automation.CompletionResult]::new('pull', 'pull', 'Command', 'pull')
            $completions += [System.Management.Automation.CompletionResult]::new('forget', 'forget', 'Command', 'forget')
            break
        }
        208 {
            break
        }
        209 {
            break
        }
        210 {
            break
        }
        211 {
            break
        }
        212 {
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'List configured MCP servers')
            $completions += [System.Management.Automation.CompletionResult]::new('get', 'get', 'Command', 'Show details for one configured MCP server')
            $completions += [System.Management.Automation.CompletionResult]::new('add', 'add', 'Command', 'Add an MCP server entry to config')
            $completions += [System.Management.Automation.CompletionResult]::new('remove', 'remove', 'Command', 'Remove an MCP server entry from config')
            $completions += [System.Management.Automation.CompletionResult]::new('auth', 'auth', 'Command', 'Authenticate with an MCP server')
            $completions += [System.Management.Automation.CompletionResult]::new('logout', 'logout', 'Command', 'Remove stored credentials for an MCP server')
            $completions += [System.Management.Automation.CompletionResult]::new('debug', 'debug', 'Command', 'Connect to an MCP server and list its tools and prompts')
            break
        }
        213 {
            break
        }
        214 {
            break
        }
        215 {
            break
        }
        216 {
            break
        }
        217 {
            break
        }
        218 {
            break
        }
        219 {
            break
        }
        220 {
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'list')
            $completions += [System.Management.Automation.CompletionResult]::new('remove', 'remove', 'Command', 'remove')
            $completions += [System.Management.Automation.CompletionResult]::new('update', 'update', 'Command', 'update')
            break
        }
        221 {
            break
        }
        222 {
            break
        }
        223 {
            break
        }
        224 {
            break
        }
        225 {
            $completions += [System.Management.Automation.CompletionResult]::new('login', 'login', 'Command', 'login')
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'list')
            $completions += [System.Management.Automation.CompletionResult]::new('logout', 'logout', 'Command', 'logout')
            break
        }
        226 {
            break
        }
        227 {
            break
        }
        228 {
            break
        }
        229 {
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'list')
            $completions += [System.Management.Automation.CompletionResult]::new('use', 'use', 'Command', 'use')
            break
        }
        230 {
            break
        }
        231 {
            break
        }
        232 {
            break
        }
        233 {
            break
        }
        234 {
            break
        }
        235 {
            $completions += [System.Management.Automation.CompletionResult]::new('start', 'start', 'Command', 'start')
            $completions += [System.Management.Automation.CompletionResult]::new('stop', 'stop', 'Command', 'stop')
            $completions += [System.Management.Automation.CompletionResult]::new('share', 'share', 'Command', 'share')
            $completions += [System.Management.Automation.CompletionResult]::new('unshare', 'unshare', 'Command', 'unshare')
            $completions += [System.Management.Automation.CompletionResult]::new('status', 'status', 'Command', 'status')
            break
        }
        236 {
            break
        }
        237 {
            break
        }
        238 {
            break
        }
        239 {
            break
        }
        240 {
            break
        }
        241 {
            $completions += [System.Management.Automation.CompletionResult]::new('explain', 'explain', 'Command', 'explain')
            $completions += [System.Management.Automation.CompletionResult]::new('stats', 'stats', 'Command', 'stats')
            break
        }
        242 {
            break
        }
        243 {
            break
        }
        244 {
            $completions += [System.Management.Automation.CompletionResult]::new('list', 'list', 'Command', 'list')
            $completions += [System.Management.Automation.CompletionResult]::new('show', 'show', 'Command', 'show')
            $completions += [System.Management.Automation.CompletionResult]::new('forget', 'forget', 'Command', 'forget')
            $completions += [System.Management.Automation.CompletionResult]::new('export', 'export', 'Command', 'export')
            break
        }
        245 {
            break
        }
        246 {
            break
        }
        247 {
            break
        }
        248 {
            break
        }
        249 {
            break
        }
        250 {
            $completions += [System.Management.Automation.CompletionResult]::new('run', 'run', 'Command', 'run')
            break
        }
        251 {
            break
        }
        252 {
            break
        }
        253 {
            break
        }
        254 {
            break
        }
        255 {
            break
        }
    }

    $completions | Where-Object { $_.CompletionText.StartsWith($wordToComplete, [System.StringComparison]::Ordinal) }
}

Register-ArgumentCompleter -Native -CommandName @('freedas') -ScriptBlock $scriptBlock
