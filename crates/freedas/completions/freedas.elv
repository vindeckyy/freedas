# Elvish completion for freedas
use str

var _freedas_val_flags = [
    &'0:--cd'=$true
    &'0:-C'=$true
    &'0:--profile'=$true
    &'0:-p'=$true
    &'0:--config'=$true
    &'0:--set'=$true
    &'0:--sandbox'=$true
    &'0:-s'=$true
    &'0:--add-dir'=$true
    &'0:--local-provider'=$true
    &'0:--session'=$true
    &'0:-S'=$true
    &'0:--worktree'=$false
    &'0:--agent'=$true
    &'0:--model'=$true
    &'0:-m'=$true
    &'0:--variant'=$true
    &'0:--image'=$true
    &'0:-i'=$true
    &'1:--format'=$true
    &'1:--color'=$true
    &'1:--file'=$true
    &'1:-f'=$true
    &'1:--image'=$true
    &'1:-i'=$true
    &'1:--output-schema'=$true
    &'1:--output-last-message'=$true
    &'1:-o'=$true
    &'1:--attach'=$true
    &'1:--title'=$true
    &'1:--worktree'=$false
    &'1:--session'=$true
    &'1:-S'=$true
    &'1:--model'=$true
    &'1:-m'=$true
    &'1:--variant'=$true
    &'1:--cd'=$true
    &'1:-C'=$true
    &'1:--profile'=$true
    &'1:-p'=$true
    &'1:--config'=$true
    &'1:--set'=$true
    &'1:--sandbox'=$true
    &'1:-s'=$true
    &'1:--add-dir'=$true
    &'1:--local-provider'=$true
    &'1:--agent'=$true
    &'2:--format'=$true
    &'2:--color'=$true
    &'2:--image'=$true
    &'2:-i'=$true
    &'2:--output-schema'=$true
    &'2:--output-last-message'=$true
    &'2:-o'=$true
    &'2:--title'=$true
    &'2:--worktree'=$false
    &'2:--model'=$true
    &'2:-m'=$true
    &'2:--variant'=$true
    &'2:--cd'=$true
    &'2:-C'=$true
    &'2:--profile'=$true
    &'2:-p'=$true
    &'2:--config'=$true
    &'2:--set'=$true
    &'2:--sandbox'=$true
    &'2:-s'=$true
    &'2:--add-dir'=$true
    &'2:--local-provider'=$true
    &'2:--agent'=$true
    &'3:--format'=$true
    &'3:--color'=$true
    &'3:--image'=$true
    &'3:-i'=$true
    &'3:--output-schema'=$true
    &'3:--output-last-message'=$true
    &'3:-o'=$true
    &'3:--title'=$true
    &'3:--worktree'=$false
    &'3:--model'=$true
    &'3:-m'=$true
    &'3:--variant'=$true
    &'3:--cd'=$true
    &'3:-C'=$true
    &'3:--profile'=$true
    &'3:-p'=$true
    &'3:--config'=$true
    &'3:--set'=$true
    &'3:--sandbox'=$true
    &'3:-s'=$true
    &'3:--add-dir'=$true
    &'3:--local-provider'=$true
    &'3:--agent'=$true
    &'4:--base'=$true
    &'4:--commit'=$true
    &'4:--title'=$true
    &'4:--format'=$true
    &'4:--color'=$true
    &'4:--image'=$true
    &'4:-i'=$true
    &'4:--output-schema'=$true
    &'4:--output-last-message'=$true
    &'4:-o'=$true
    &'4:--worktree'=$false
    &'4:--model'=$true
    &'4:-m'=$true
    &'4:--variant'=$true
    &'4:--cd'=$true
    &'4:-C'=$true
    &'4:--profile'=$true
    &'4:-p'=$true
    &'4:--config'=$true
    &'4:--set'=$true
    &'4:--sandbox'=$true
    &'4:-s'=$true
    &'4:--add-dir'=$true
    &'4:--local-provider'=$true
    &'4:--agent'=$true
    &'10:--base'=$true
    &'10:--commit'=$true
    &'10:--title'=$true
    &'10:--format'=$true
    &'10:--color'=$true
    &'10:--output-last-message'=$true
    &'10:-o'=$true
    &'10:--model'=$true
    &'10:-m'=$true
    &'10:--variant'=$true
    &'10:--cd'=$true
    &'10:-C'=$true
    &'10:--profile'=$true
    &'10:-p'=$true
    &'10:--config'=$true
    &'10:--set'=$true
    &'10:--sandbox'=$true
    &'10:-s'=$true
    &'10:--add-dir'=$true
    &'10:--local-provider'=$true
    &'10:--agent'=$true
    &'11:--model'=$true
    &'11:-m'=$true
    &'11:--variant'=$true
    &'11:--image'=$true
    &'11:-i'=$true
    &'11:--cd'=$true
    &'11:-C'=$true
    &'11:--profile'=$true
    &'11:-p'=$true
    &'11:--config'=$true
    &'11:--set'=$true
    &'11:--sandbox'=$true
    &'11:-s'=$true
    &'11:--add-dir'=$true
    &'11:--local-provider'=$true
    &'11:--agent'=$true
    &'12:--model'=$true
    &'12:-m'=$true
    &'12:--variant'=$true
    &'12:--image'=$true
    &'12:-i'=$true
    &'12:--cd'=$true
    &'12:-C'=$true
    &'12:--profile'=$true
    &'12:-p'=$true
    &'12:--config'=$true
    &'12:--set'=$true
    &'12:--sandbox'=$true
    &'12:-s'=$true
    &'12:--add-dir'=$true
    &'12:--local-provider'=$true
    &'12:--agent'=$true
    &'13:--cd'=$true
    &'13:-C'=$true
    &'13:--profile'=$true
    &'13:-p'=$true
    &'13:--config'=$true
    &'13:--set'=$true
    &'13:--sandbox'=$true
    &'13:-s'=$true
    &'13:--add-dir'=$true
    &'13:--local-provider'=$true
    &'13:--agent'=$true
    &'14:--cd'=$true
    &'14:-C'=$true
    &'14:--profile'=$true
    &'14:-p'=$true
    &'14:--config'=$true
    &'14:--set'=$true
    &'14:--sandbox'=$true
    &'14:-s'=$true
    &'14:--add-dir'=$true
    &'14:--local-provider'=$true
    &'14:--agent'=$true
    &'15:--cd'=$true
    &'15:-C'=$true
    &'15:--profile'=$true
    &'15:-p'=$true
    &'15:--config'=$true
    &'15:--set'=$true
    &'15:--sandbox'=$true
    &'15:-s'=$true
    &'15:--add-dir'=$true
    &'15:--local-provider'=$true
    &'15:--agent'=$true
    &'19:--cd'=$true
    &'19:-C'=$true
    &'19:--profile'=$true
    &'19:-p'=$true
    &'19:--config'=$true
    &'19:--set'=$true
    &'19:--sandbox'=$true
    &'19:-s'=$true
    &'19:--add-dir'=$true
    &'19:--local-provider'=$true
    &'19:--agent'=$true
    &'20:--cd'=$true
    &'20:-C'=$true
    &'20:--profile'=$true
    &'20:-p'=$true
    &'20:--config'=$true
    &'20:--set'=$true
    &'20:--sandbox'=$true
    &'20:-s'=$true
    &'20:--add-dir'=$true
    &'20:--local-provider'=$true
    &'20:--agent'=$true
    &'21:--cd'=$true
    &'21:-C'=$true
    &'21:--profile'=$true
    &'21:-p'=$true
    &'21:--config'=$true
    &'21:--set'=$true
    &'21:--sandbox'=$true
    &'21:-s'=$true
    &'21:--add-dir'=$true
    &'21:--local-provider'=$true
    &'21:--agent'=$true
    &'22:--cd'=$true
    &'22:-C'=$true
    &'22:--profile'=$true
    &'22:-p'=$true
    &'22:--config'=$true
    &'22:--set'=$true
    &'22:--sandbox'=$true
    &'22:-s'=$true
    &'22:--add-dir'=$true
    &'22:--local-provider'=$true
    &'22:--agent'=$true
    &'23:--cd'=$true
    &'23:-C'=$true
    &'23:--profile'=$true
    &'23:-p'=$true
    &'23:--config'=$true
    &'23:--set'=$true
    &'23:--sandbox'=$true
    &'23:-s'=$true
    &'23:--add-dir'=$true
    &'23:--local-provider'=$true
    &'23:--agent'=$true
    &'29:--cd'=$true
    &'29:-C'=$true
    &'29:--profile'=$true
    &'29:-p'=$true
    &'29:--config'=$true
    &'29:--set'=$true
    &'29:--sandbox'=$true
    &'29:-s'=$true
    &'29:--add-dir'=$true
    &'29:--local-provider'=$true
    &'29:--agent'=$true
    &'30:--cd'=$true
    &'30:-C'=$true
    &'30:--profile'=$true
    &'30:-p'=$true
    &'30:--config'=$true
    &'30:--set'=$true
    &'30:--sandbox'=$true
    &'30:-s'=$true
    &'30:--add-dir'=$true
    &'30:--local-provider'=$true
    &'30:--agent'=$true
    &'31:--cd'=$true
    &'31:-C'=$true
    &'31:--profile'=$true
    &'31:-p'=$true
    &'31:--config'=$true
    &'31:--set'=$true
    &'31:--sandbox'=$true
    &'31:-s'=$true
    &'31:--add-dir'=$true
    &'31:--local-provider'=$true
    &'31:--agent'=$true
    &'32:--cd'=$true
    &'32:-C'=$true
    &'32:--profile'=$true
    &'32:-p'=$true
    &'32:--config'=$true
    &'32:--set'=$true
    &'32:--sandbox'=$true
    &'32:-s'=$true
    &'32:--add-dir'=$true
    &'32:--local-provider'=$true
    &'32:--agent'=$true
    &'33:--mode'=$true
    &'33:--network'=$true
    &'33:--cd'=$true
    &'33:-C'=$true
    &'33:--profile'=$true
    &'33:-p'=$true
    &'33:--config'=$true
    &'33:--set'=$true
    &'33:--sandbox'=$true
    &'33:-s'=$true
    &'33:--add-dir'=$true
    &'33:--local-provider'=$true
    &'33:--agent'=$true
    &'34:--bin-name'=$true
    &'34:--cd'=$true
    &'34:-C'=$true
    &'34:--profile'=$true
    &'34:-p'=$true
    &'34:--config'=$true
    &'34:--set'=$true
    &'34:--sandbox'=$true
    &'34:-s'=$true
    &'34:--add-dir'=$true
    &'34:--local-provider'=$true
    &'34:--agent'=$true
    &'35:--target'=$true
    &'35:--cd'=$true
    &'35:-C'=$true
    &'35:--profile'=$true
    &'35:-p'=$true
    &'35:--config'=$true
    &'35:--set'=$true
    &'35:--sandbox'=$true
    &'35:-s'=$true
    &'35:--add-dir'=$true
    &'35:--local-provider'=$true
    &'35:--agent'=$true
    &'36:--cd'=$true
    &'36:-C'=$true
    &'36:--profile'=$true
    &'36:-p'=$true
    &'36:--config'=$true
    &'36:--set'=$true
    &'36:--sandbox'=$true
    &'36:-s'=$true
    &'36:--add-dir'=$true
    &'36:--local-provider'=$true
    &'36:--agent'=$true
    &'37:--rules'=$true
    &'37:-r'=$true
    &'37:--cd'=$true
    &'37:-C'=$true
    &'37:--profile'=$true
    &'37:-p'=$true
    &'37:--config'=$true
    &'37:--set'=$true
    &'37:--sandbox'=$true
    &'37:-s'=$true
    &'37:--add-dir'=$true
    &'37:--local-provider'=$true
    &'37:--agent'=$true
    &'41:--session'=$true
    &'41:-S'=$true
    &'41:--cd'=$true
    &'41:-C'=$true
    &'41:--profile'=$true
    &'41:-p'=$true
    &'41:--config'=$true
    &'41:--set'=$true
    &'41:--sandbox'=$true
    &'41:-s'=$true
    &'41:--add-dir'=$true
    &'41:--local-provider'=$true
    &'41:--agent'=$true
    &'42:--cd'=$true
    &'42:-C'=$true
    &'42:--profile'=$true
    &'42:-p'=$true
    &'42:--config'=$true
    &'42:--set'=$true
    &'42:--sandbox'=$true
    &'42:-s'=$true
    &'42:--add-dir'=$true
    &'42:--local-provider'=$true
    &'42:--agent'=$true
    &'43:--cd'=$true
    &'43:-C'=$true
    &'43:--profile'=$true
    &'43:-p'=$true
    &'43:--config'=$true
    &'43:--set'=$true
    &'43:--sandbox'=$true
    &'43:-s'=$true
    &'43:--add-dir'=$true
    &'43:--local-provider'=$true
    &'43:--agent'=$true
    &'44:--cd'=$true
    &'44:-C'=$true
    &'44:--profile'=$true
    &'44:-p'=$true
    &'44:--config'=$true
    &'44:--set'=$true
    &'44:--sandbox'=$true
    &'44:-s'=$true
    &'44:--add-dir'=$true
    &'44:--local-provider'=$true
    &'44:--agent'=$true
    &'45:--cd'=$true
    &'45:-C'=$true
    &'45:--profile'=$true
    &'45:-p'=$true
    &'45:--config'=$true
    &'45:--set'=$true
    &'45:--sandbox'=$true
    &'45:-s'=$true
    &'45:--add-dir'=$true
    &'45:--local-provider'=$true
    &'45:--agent'=$true
    &'46:--cd'=$true
    &'46:-C'=$true
    &'46:--profile'=$true
    &'46:-p'=$true
    &'46:--config'=$true
    &'46:--set'=$true
    &'46:--sandbox'=$true
    &'46:-s'=$true
    &'46:--add-dir'=$true
    &'46:--local-provider'=$true
    &'46:--agent'=$true
    &'47:--cd'=$true
    &'47:-C'=$true
    &'47:--profile'=$true
    &'47:-p'=$true
    &'47:--config'=$true
    &'47:--set'=$true
    &'47:--sandbox'=$true
    &'47:-s'=$true
    &'47:--add-dir'=$true
    &'47:--local-provider'=$true
    &'47:--agent'=$true
    &'48:--at'=$true
    &'48:--cd'=$true
    &'48:-C'=$true
    &'48:--profile'=$true
    &'48:-p'=$true
    &'48:--config'=$true
    &'48:--set'=$true
    &'48:--sandbox'=$true
    &'48:-s'=$true
    &'48:--add-dir'=$true
    &'48:--local-provider'=$true
    &'48:--agent'=$true
    &'49:--cd'=$true
    &'49:-C'=$true
    &'49:--profile'=$true
    &'49:-p'=$true
    &'49:--config'=$true
    &'49:--set'=$true
    &'49:--sandbox'=$true
    &'49:-s'=$true
    &'49:--add-dir'=$true
    &'49:--local-provider'=$true
    &'49:--agent'=$true
    &'58:--output'=$true
    &'58:--cd'=$true
    &'58:-C'=$true
    &'58:--profile'=$true
    &'58:-p'=$true
    &'58:--config'=$true
    &'58:--set'=$true
    &'58:--sandbox'=$true
    &'58:-s'=$true
    &'58:--add-dir'=$true
    &'58:--local-provider'=$true
    &'58:--agent'=$true
    &'59:--cd'=$true
    &'59:-C'=$true
    &'59:--profile'=$true
    &'59:-p'=$true
    &'59:--config'=$true
    &'59:--set'=$true
    &'59:--sandbox'=$true
    &'59:-s'=$true
    &'59:--add-dir'=$true
    &'59:--local-provider'=$true
    &'59:--agent'=$true
    &'60:--days'=$true
    &'60:--project'=$true
    &'60:--cd'=$true
    &'60:-C'=$true
    &'60:--profile'=$true
    &'60:-p'=$true
    &'60:--config'=$true
    &'60:--set'=$true
    &'60:--sandbox'=$true
    &'60:-s'=$true
    &'60:--add-dir'=$true
    &'60:--local-provider'=$true
    &'60:--agent'=$true
    &'61:--dir'=$true
    &'61:--memory'=$true
    &'61:--cd'=$true
    &'61:-C'=$true
    &'61:--profile'=$true
    &'61:-p'=$true
    &'61:--config'=$true
    &'61:--set'=$true
    &'61:--sandbox'=$true
    &'61:-s'=$true
    &'61:--add-dir'=$true
    &'61:--local-provider'=$true
    &'61:--agent'=$true
    &'62:--cd'=$true
    &'62:-C'=$true
    &'62:--profile'=$true
    &'62:-p'=$true
    &'62:--config'=$true
    &'62:--set'=$true
    &'62:--sandbox'=$true
    &'62:-s'=$true
    &'62:--add-dir'=$true
    &'62:--local-provider'=$true
    &'62:--agent'=$true
    &'63:--id'=$true
    &'63:--description'=$true
    &'63:--mode'=$true
    &'63:--model'=$true
    &'63:--permission'=$true
    &'63:--cd'=$true
    &'63:-C'=$true
    &'63:--profile'=$true
    &'63:-p'=$true
    &'63:--config'=$true
    &'63:--set'=$true
    &'63:--sandbox'=$true
    &'63:-s'=$true
    &'63:--add-dir'=$true
    &'63:--local-provider'=$true
    &'63:--agent'=$true
    &'64:--cd'=$true
    &'64:-C'=$true
    &'64:--profile'=$true
    &'64:-p'=$true
    &'64:--config'=$true
    &'64:--set'=$true
    &'64:--sandbox'=$true
    &'64:-s'=$true
    &'64:--add-dir'=$true
    &'64:--local-provider'=$true
    &'64:--agent'=$true
    &'69:--cd'=$true
    &'69:-C'=$true
    &'69:--profile'=$true
    &'69:-p'=$true
    &'69:--config'=$true
    &'69:--set'=$true
    &'69:--sandbox'=$true
    &'69:-s'=$true
    &'69:--add-dir'=$true
    &'69:--local-provider'=$true
    &'69:--agent'=$true
    &'70:--cd'=$true
    &'70:-C'=$true
    &'70:--profile'=$true
    &'70:-p'=$true
    &'70:--config'=$true
    &'70:--set'=$true
    &'70:--sandbox'=$true
    &'70:-s'=$true
    &'70:--add-dir'=$true
    &'70:--local-provider'=$true
    &'70:--agent'=$true
    &'71:--dir'=$true
    &'71:--cd'=$true
    &'71:-C'=$true
    &'71:--profile'=$true
    &'71:-p'=$true
    &'71:--config'=$true
    &'71:--set'=$true
    &'71:--sandbox'=$true
    &'71:-s'=$true
    &'71:--add-dir'=$true
    &'71:--local-provider'=$true
    &'71:--agent'=$true
    &'72:--cd'=$true
    &'72:-C'=$true
    &'72:--profile'=$true
    &'72:-p'=$true
    &'72:--config'=$true
    &'72:--set'=$true
    &'72:--sandbox'=$true
    &'72:-s'=$true
    &'72:--add-dir'=$true
    &'72:--local-provider'=$true
    &'72:--agent'=$true
    &'73:--cd'=$true
    &'73:-C'=$true
    &'73:--profile'=$true
    &'73:-p'=$true
    &'73:--config'=$true
    &'73:--set'=$true
    &'73:--sandbox'=$true
    &'73:-s'=$true
    &'73:--add-dir'=$true
    &'73:--local-provider'=$true
    &'73:--agent'=$true
    &'80:--cd'=$true
    &'80:-C'=$true
    &'80:--profile'=$true
    &'80:-p'=$true
    &'80:--config'=$true
    &'80:--set'=$true
    &'80:--sandbox'=$true
    &'80:-s'=$true
    &'80:--add-dir'=$true
    &'80:--local-provider'=$true
    &'80:--agent'=$true
    &'81:--cd'=$true
    &'81:-C'=$true
    &'81:--profile'=$true
    &'81:-p'=$true
    &'81:--config'=$true
    &'81:--set'=$true
    &'81:--sandbox'=$true
    &'81:-s'=$true
    &'81:--add-dir'=$true
    &'81:--local-provider'=$true
    &'81:--agent'=$true
    &'82:--cd'=$true
    &'82:-C'=$true
    &'82:--profile'=$true
    &'82:-p'=$true
    &'82:--config'=$true
    &'82:--set'=$true
    &'82:--sandbox'=$true
    &'82:-s'=$true
    &'82:--add-dir'=$true
    &'82:--local-provider'=$true
    &'82:--agent'=$true
    &'83:--url'=$true
    &'83:--env'=$true
    &'83:--bearer-token-env-var'=$true
    &'83:--cd'=$true
    &'83:-C'=$true
    &'83:--profile'=$true
    &'83:-p'=$true
    &'83:--config'=$true
    &'83:--set'=$true
    &'83:--sandbox'=$true
    &'83:-s'=$true
    &'83:--add-dir'=$true
    &'83:--local-provider'=$true
    &'83:--agent'=$true
    &'84:--cd'=$true
    &'84:-C'=$true
    &'84:--profile'=$true
    &'84:-p'=$true
    &'84:--config'=$true
    &'84:--set'=$true
    &'84:--sandbox'=$true
    &'84:-s'=$true
    &'84:--add-dir'=$true
    &'84:--local-provider'=$true
    &'84:--agent'=$true
    &'85:--oauth-client-id'=$true
    &'85:--oauth-client-secret'=$true
    &'85:--scopes'=$true
    &'85:--cd'=$true
    &'85:-C'=$true
    &'85:--profile'=$true
    &'85:-p'=$true
    &'85:--config'=$true
    &'85:--set'=$true
    &'85:--sandbox'=$true
    &'85:-s'=$true
    &'85:--add-dir'=$true
    &'85:--local-provider'=$true
    &'85:--agent'=$true
    &'86:--cd'=$true
    &'86:-C'=$true
    &'86:--profile'=$true
    &'86:-p'=$true
    &'86:--config'=$true
    &'86:--set'=$true
    &'86:--sandbox'=$true
    &'86:-s'=$true
    &'86:--add-dir'=$true
    &'86:--local-provider'=$true
    &'86:--agent'=$true
    &'87:--cd'=$true
    &'87:-C'=$true
    &'87:--profile'=$true
    &'87:-p'=$true
    &'87:--config'=$true
    &'87:--set'=$true
    &'87:--sandbox'=$true
    &'87:-s'=$true
    &'87:--add-dir'=$true
    &'87:--local-provider'=$true
    &'87:--agent'=$true
    &'97:--cd'=$true
    &'97:-C'=$true
    &'97:--profile'=$true
    &'97:-p'=$true
    &'97:--config'=$true
    &'97:--set'=$true
    &'97:--sandbox'=$true
    &'97:-s'=$true
    &'97:--add-dir'=$true
    &'97:--local-provider'=$true
    &'97:--agent'=$true
    &'98:--cd'=$true
    &'98:-C'=$true
    &'98:--profile'=$true
    &'98:-p'=$true
    &'98:--config'=$true
    &'98:--set'=$true
    &'98:--sandbox'=$true
    &'98:-s'=$true
    &'98:--add-dir'=$true
    &'98:--local-provider'=$true
    &'98:--agent'=$true
    &'99:--cd'=$true
    &'99:-C'=$true
    &'99:--profile'=$true
    &'99:-p'=$true
    &'99:--config'=$true
    &'99:--set'=$true
    &'99:--sandbox'=$true
    &'99:-s'=$true
    &'99:--add-dir'=$true
    &'99:--local-provider'=$true
    &'99:--agent'=$true
    &'100:--cd'=$true
    &'100:-C'=$true
    &'100:--profile'=$true
    &'100:-p'=$true
    &'100:--config'=$true
    &'100:--set'=$true
    &'100:--sandbox'=$true
    &'100:-s'=$true
    &'100:--add-dir'=$true
    &'100:--local-provider'=$true
    &'100:--agent'=$true
    &'106:--cd'=$true
    &'106:-C'=$true
    &'106:--profile'=$true
    &'106:-p'=$true
    &'106:--config'=$true
    &'106:--set'=$true
    &'106:--sandbox'=$true
    &'106:-s'=$true
    &'106:--add-dir'=$true
    &'106:--local-provider'=$true
    &'106:--agent'=$true
    &'107:--cd'=$true
    &'107:-C'=$true
    &'107:--profile'=$true
    &'107:-p'=$true
    &'107:--config'=$true
    &'107:--set'=$true
    &'107:--sandbox'=$true
    &'107:-s'=$true
    &'107:--add-dir'=$true
    &'107:--local-provider'=$true
    &'107:--agent'=$true
    &'108:--cd'=$true
    &'108:-C'=$true
    &'108:--profile'=$true
    &'108:-p'=$true
    &'108:--config'=$true
    &'108:--set'=$true
    &'108:--sandbox'=$true
    &'108:-s'=$true
    &'108:--add-dir'=$true
    &'108:--local-provider'=$true
    &'108:--agent'=$true
    &'109:--cd'=$true
    &'109:-C'=$true
    &'109:--profile'=$true
    &'109:-p'=$true
    &'109:--config'=$true
    &'109:--set'=$true
    &'109:--sandbox'=$true
    &'109:-s'=$true
    &'109:--add-dir'=$true
    &'109:--local-provider'=$true
    &'109:--agent'=$true
    &'110:--cd'=$true
    &'110:-C'=$true
    &'110:--profile'=$true
    &'110:-p'=$true
    &'110:--config'=$true
    &'110:--set'=$true
    &'110:--sandbox'=$true
    &'110:-s'=$true
    &'110:--add-dir'=$true
    &'110:--local-provider'=$true
    &'110:--agent'=$true
    &'116:--cd'=$true
    &'116:-C'=$true
    &'116:--profile'=$true
    &'116:-p'=$true
    &'116:--config'=$true
    &'116:--set'=$true
    &'116:--sandbox'=$true
    &'116:-s'=$true
    &'116:--add-dir'=$true
    &'116:--local-provider'=$true
    &'116:--agent'=$true
    &'117:--cd'=$true
    &'117:-C'=$true
    &'117:--profile'=$true
    &'117:-p'=$true
    &'117:--config'=$true
    &'117:--set'=$true
    &'117:--sandbox'=$true
    &'117:-s'=$true
    &'117:--add-dir'=$true
    &'117:--local-provider'=$true
    &'117:--agent'=$true
    &'118:--cd'=$true
    &'118:-C'=$true
    &'118:--profile'=$true
    &'118:-p'=$true
    &'118:--config'=$true
    &'118:--set'=$true
    &'118:--sandbox'=$true
    &'118:-s'=$true
    &'118:--add-dir'=$true
    &'118:--local-provider'=$true
    &'118:--agent'=$true
    &'123:--port'=$true
    &'123:--cd'=$true
    &'123:-C'=$true
    &'123:--profile'=$true
    &'123:-p'=$true
    &'123:--config'=$true
    &'123:--set'=$true
    &'123:--sandbox'=$true
    &'123:-s'=$true
    &'123:--add-dir'=$true
    &'123:--local-provider'=$true
    &'123:--agent'=$true
    &'124:--port'=$true
    &'124:--hostname'=$true
    &'124:--cors'=$true
    &'124:--cd'=$true
    &'124:-C'=$true
    &'124:--profile'=$true
    &'124:-p'=$true
    &'124:--config'=$true
    &'124:--set'=$true
    &'124:--sandbox'=$true
    &'124:-s'=$true
    &'124:--add-dir'=$true
    &'124:--local-provider'=$true
    &'124:--agent'=$true
    &'125:--cd'=$true
    &'125:-C'=$true
    &'125:--profile'=$true
    &'125:-p'=$true
    &'125:--config'=$true
    &'125:--set'=$true
    &'125:--sandbox'=$true
    &'125:-s'=$true
    &'125:--add-dir'=$true
    &'125:--local-provider'=$true
    &'125:--agent'=$true
    &'126:--cd'=$true
    &'126:-C'=$true
    &'126:--profile'=$true
    &'126:-p'=$true
    &'126:--config'=$true
    &'126:--set'=$true
    &'126:--sandbox'=$true
    &'126:-s'=$true
    &'126:--add-dir'=$true
    &'126:--local-provider'=$true
    &'126:--agent'=$true
    &'127:--cd'=$true
    &'127:-C'=$true
    &'127:--profile'=$true
    &'127:-p'=$true
    &'127:--config'=$true
    &'127:--set'=$true
    &'127:--sandbox'=$true
    &'127:-s'=$true
    &'127:--add-dir'=$true
    &'127:--local-provider'=$true
    &'127:--agent'=$true
    &'128:--cd'=$true
    &'128:-C'=$true
    &'128:--profile'=$true
    &'128:-p'=$true
    &'128:--config'=$true
    &'128:--set'=$true
    &'128:--sandbox'=$true
    &'128:-s'=$true
    &'128:--add-dir'=$true
    &'128:--local-provider'=$true
    &'128:--agent'=$true
    &'129:--cd'=$true
    &'129:-C'=$true
    &'129:--profile'=$true
    &'129:-p'=$true
    &'129:--config'=$true
    &'129:--set'=$true
    &'129:--sandbox'=$true
    &'129:-s'=$true
    &'129:--add-dir'=$true
    &'129:--local-provider'=$true
    &'129:--agent'=$true
    &'130:--cd'=$true
    &'130:-C'=$true
    &'130:--profile'=$true
    &'130:-p'=$true
    &'130:--config'=$true
    &'130:--set'=$true
    &'130:--sandbox'=$true
    &'130:-s'=$true
    &'130:--add-dir'=$true
    &'130:--local-provider'=$true
    &'130:--agent'=$true
    &'131:--cd'=$true
    &'131:-C'=$true
    &'131:--profile'=$true
    &'131:-p'=$true
    &'131:--config'=$true
    &'131:--set'=$true
    &'131:--sandbox'=$true
    &'131:-s'=$true
    &'131:--add-dir'=$true
    &'131:--local-provider'=$true
    &'131:--agent'=$true
    &'139:--cd'=$true
    &'139:-C'=$true
    &'139:--profile'=$true
    &'139:-p'=$true
    &'139:--config'=$true
    &'139:--set'=$true
    &'139:--sandbox'=$true
    &'139:-s'=$true
    &'139:--add-dir'=$true
    &'139:--local-provider'=$true
    &'139:--agent'=$true
    &'140:--cd'=$true
    &'140:-C'=$true
    &'140:--profile'=$true
    &'140:-p'=$true
    &'140:--config'=$true
    &'140:--set'=$true
    &'140:--sandbox'=$true
    &'140:-s'=$true
    &'140:--add-dir'=$true
    &'140:--local-provider'=$true
    &'140:--agent'=$true
    &'141:--cd'=$true
    &'141:-C'=$true
    &'141:--profile'=$true
    &'141:-p'=$true
    &'141:--config'=$true
    &'141:--set'=$true
    &'141:--sandbox'=$true
    &'141:-s'=$true
    &'141:--add-dir'=$true
    &'141:--local-provider'=$true
    &'141:--agent'=$true
    &'146:--cd'=$true
    &'146:-C'=$true
    &'146:--profile'=$true
    &'146:-p'=$true
    &'146:--config'=$true
    &'146:--set'=$true
    &'146:--sandbox'=$true
    &'146:-s'=$true
    &'146:--add-dir'=$true
    &'146:--local-provider'=$true
    &'146:--agent'=$true
    &'147:--cd'=$true
    &'147:-C'=$true
    &'147:--profile'=$true
    &'147:-p'=$true
    &'147:--config'=$true
    &'147:--set'=$true
    &'147:--sandbox'=$true
    &'147:-s'=$true
    &'147:--add-dir'=$true
    &'147:--local-provider'=$true
    &'147:--agent'=$true
    &'148:--cd'=$true
    &'148:-C'=$true
    &'148:--profile'=$true
    &'148:-p'=$true
    &'148:--config'=$true
    &'148:--set'=$true
    &'148:--sandbox'=$true
    &'148:-s'=$true
    &'148:--add-dir'=$true
    &'148:--local-provider'=$true
    &'148:--agent'=$true
    &'149:--cd'=$true
    &'149:-C'=$true
    &'149:--profile'=$true
    &'149:-p'=$true
    &'149:--config'=$true
    &'149:--set'=$true
    &'149:--sandbox'=$true
    &'149:-s'=$true
    &'149:--add-dir'=$true
    &'149:--local-provider'=$true
    &'149:--agent'=$true
    &'150:--cd'=$true
    &'150:-C'=$true
    &'150:--profile'=$true
    &'150:-p'=$true
    &'150:--config'=$true
    &'150:--set'=$true
    &'150:--sandbox'=$true
    &'150:-s'=$true
    &'150:--add-dir'=$true
    &'150:--local-provider'=$true
    &'150:--agent'=$true
    &'157:--cd'=$true
    &'157:-C'=$true
    &'157:--profile'=$true
    &'157:-p'=$true
    &'157:--config'=$true
    &'157:--set'=$true
    &'157:--sandbox'=$true
    &'157:-s'=$true
    &'157:--add-dir'=$true
    &'157:--local-provider'=$true
    &'157:--agent'=$true
    &'158:--cd'=$true
    &'158:-C'=$true
    &'158:--profile'=$true
    &'158:-p'=$true
    &'158:--config'=$true
    &'158:--set'=$true
    &'158:--sandbox'=$true
    &'158:-s'=$true
    &'158:--add-dir'=$true
    &'158:--local-provider'=$true
    &'158:--agent'=$true
    &'159:--suite'=$true
    &'159:--repeat'=$true
    &'159:--router'=$true
    &'159:--model'=$true
    &'159:--cd'=$true
    &'159:-C'=$true
    &'159:--profile'=$true
    &'159:-p'=$true
    &'159:--config'=$true
    &'159:--set'=$true
    &'159:--sandbox'=$true
    &'159:-s'=$true
    &'159:--add-dir'=$true
    &'159:--local-provider'=$true
    &'159:--agent'=$true
    &'163:--cd'=$true
    &'163:-C'=$true
    &'163:--profile'=$true
    &'163:-p'=$true
    &'163:--config'=$true
    &'163:--set'=$true
    &'163:--sandbox'=$true
    &'163:-s'=$true
    &'163:--add-dir'=$true
    &'163:--local-provider'=$true
    &'163:--agent'=$true
    &'164:--cd'=$true
    &'164:-C'=$true
    &'164:--profile'=$true
    &'164:-p'=$true
    &'164:--config'=$true
    &'164:--set'=$true
    &'164:--sandbox'=$true
    &'164:-s'=$true
    &'164:--add-dir'=$true
    &'164:--local-provider'=$true
    &'164:--agent'=$true
    &'165:--cd'=$true
    &'165:-C'=$true
    &'165:--profile'=$true
    &'165:-p'=$true
    &'165:--config'=$true
    &'165:--set'=$true
    &'165:--sandbox'=$true
    &'165:-s'=$true
    &'165:--add-dir'=$true
    &'165:--local-provider'=$true
    &'165:--agent'=$true
]

var _freedas_sub_next = [
    &'0:run'='1'
    &'0:exec'='1'
    &'0:e'='1'
    &'0:review'='10'
    &'0:resume'='11'
    &'0:fork'='12'
    &'0:apply'='13'
    &'0:a'='13'
    &'0:login'='14'
    &'0:logout'='19'
    &'0:features'='20'
    &'0:archive'='29'
    &'0:unarchive'='30'
    &'0:delete'='31'
    &'0:doctor'='32'
    &'0:sandbox'='33'
    &'0:completion'='34'
    &'0:hooks'='35'
    &'0:execpolicy'='36'
    &'0:attach'='41'
    &'0:pr'='42'
    &'0:session'='43'
    &'0:export'='58'
    &'0:import'='59'
    &'0:stats'='60'
    &'0:sync'='61'
    &'0:agent'='62'
    &'0:skill'='69'
    &'0:mcp'='80'
    &'0:plugin'='97'
    &'0:models'='106'
    &'0:providers'='107'
    &'0:workspace'='116'
    &'0:web'='123'
    &'0:serve'='124'
    &'0:acp'='125'
    &'0:relay'='126'
    &'0:router'='139'
    &'0:memory'='146'
    &'0:rules'='157'
    &'0:bench'='158'
    &'0:debug'='163'
    &'0:upgrade'='164'
    &'0:uninstall'='165'
    &'0:help'='166'
    &'1:resume'='2'
    &'1:fork'='3'
    &'1:review'='4'
    &'1:help'='5'
    &'5:resume'='6'
    &'5:fork'='7'
    &'5:review'='8'
    &'5:help'='9'
    &'14:status'='15'
    &'14:help'='16'
    &'16:status'='17'
    &'16:help'='18'
    &'20:list'='21'
    &'20:enable'='22'
    &'20:disable'='23'
    &'20:help'='24'
    &'24:list'='25'
    &'24:enable'='26'
    &'24:disable'='27'
    &'24:help'='28'
    &'36:check'='37'
    &'36:help'='38'
    &'38:check'='39'
    &'38:help'='40'
    &'43:list'='44'
    &'43:delete'='45'
    &'43:archive'='46'
    &'43:unarchive'='47'
    &'43:fork'='48'
    &'43:rename'='49'
    &'43:help'='50'
    &'50:list'='51'
    &'50:delete'='52'
    &'50:archive'='53'
    &'50:unarchive'='54'
    &'50:fork'='55'
    &'50:rename'='56'
    &'50:help'='57'
    &'62:create'='63'
    &'62:list'='64'
    &'62:help'='65'
    &'65:create'='66'
    &'65:list'='67'
    &'65:help'='68'
    &'69:list'='70'
    &'69:push'='71'
    &'69:pull'='72'
    &'69:forget'='73'
    &'69:help'='74'
    &'74:list'='75'
    &'74:push'='76'
    &'74:pull'='77'
    &'74:forget'='78'
    &'74:help'='79'
    &'80:list'='81'
    &'80:get'='82'
    &'80:add'='83'
    &'80:remove'='84'
    &'80:auth'='85'
    &'80:login'='85'
    &'80:logout'='86'
    &'80:debug'='87'
    &'80:help'='88'
    &'88:list'='89'
    &'88:get'='90'
    &'88:add'='91'
    &'88:remove'='92'
    &'88:auth'='93'
    &'88:logout'='94'
    &'88:debug'='95'
    &'88:help'='96'
    &'97:list'='98'
    &'97:remove'='99'
    &'97:update'='100'
    &'97:help'='101'
    &'101:list'='102'
    &'101:remove'='103'
    &'101:update'='104'
    &'101:help'='105'
    &'107:login'='108'
    &'107:list'='109'
    &'107:logout'='110'
    &'107:help'='111'
    &'111:login'='112'
    &'111:list'='113'
    &'111:logout'='114'
    &'111:help'='115'
    &'116:list'='117'
    &'116:use'='118'
    &'116:help'='119'
    &'119:list'='120'
    &'119:use'='121'
    &'119:help'='122'
    &'126:start'='127'
    &'126:stop'='128'
    &'126:share'='129'
    &'126:unshare'='130'
    &'126:status'='131'
    &'126:help'='132'
    &'132:start'='133'
    &'132:stop'='134'
    &'132:share'='135'
    &'132:unshare'='136'
    &'132:status'='137'
    &'132:help'='138'
    &'139:explain'='140'
    &'139:stats'='141'
    &'139:help'='142'
    &'142:explain'='143'
    &'142:stats'='144'
    &'142:help'='145'
    &'146:list'='147'
    &'146:show'='148'
    &'146:forget'='149'
    &'146:export'='150'
    &'146:help'='151'
    &'151:list'='152'
    &'151:show'='153'
    &'151:forget'='154'
    &'151:export'='155'
    &'151:help'='156'
    &'158:run'='159'
    &'158:help'='160'
    &'160:run'='161'
    &'160:help'='162'
    &'166:run'='167'
    &'166:review'='171'
    &'166:resume'='172'
    &'166:fork'='173'
    &'166:apply'='174'
    &'166:login'='175'
    &'166:logout'='177'
    &'166:features'='178'
    &'166:archive'='182'
    &'166:unarchive'='183'
    &'166:delete'='184'
    &'166:doctor'='185'
    &'166:sandbox'='186'
    &'166:completion'='187'
    &'166:hooks'='188'
    &'166:execpolicy'='189'
    &'166:attach'='191'
    &'166:pr'='192'
    &'166:session'='193'
    &'166:export'='200'
    &'166:import'='201'
    &'166:stats'='202'
    &'166:sync'='203'
    &'166:agent'='204'
    &'166:skill'='207'
    &'166:mcp'='212'
    &'166:plugin'='220'
    &'166:models'='224'
    &'166:providers'='225'
    &'166:workspace'='229'
    &'166:web'='232'
    &'166:serve'='233'
    &'166:acp'='234'
    &'166:relay'='235'
    &'166:router'='241'
    &'166:memory'='244'
    &'166:rules'='249'
    &'166:bench'='250'
    &'166:debug'='252'
    &'166:upgrade'='253'
    &'166:uninstall'='254'
    &'166:help'='255'
    &'167:resume'='168'
    &'167:fork'='169'
    &'167:review'='170'
    &'175:status'='176'
    &'178:list'='179'
    &'178:enable'='180'
    &'178:disable'='181'
    &'189:check'='190'
    &'193:list'='194'
    &'193:delete'='195'
    &'193:archive'='196'
    &'193:unarchive'='197'
    &'193:fork'='198'
    &'193:rename'='199'
    &'204:create'='205'
    &'204:list'='206'
    &'207:list'='208'
    &'207:push'='209'
    &'207:pull'='210'
    &'207:forget'='211'
    &'212:list'='213'
    &'212:get'='214'
    &'212:add'='215'
    &'212:remove'='216'
    &'212:auth'='217'
    &'212:logout'='218'
    &'212:debug'='219'
    &'220:list'='221'
    &'220:remove'='222'
    &'220:update'='223'
    &'225:login'='226'
    &'225:list'='227'
    &'225:logout'='228'
    &'229:list'='230'
    &'229:use'='231'
    &'235:start'='236'
    &'235:stop'='237'
    &'235:share'='238'
    &'235:unshare'='239'
    &'235:status'='240'
    &'241:explain'='242'
    &'241:stats'='243'
    &'244:list'='245'
    &'244:show'='246'
    &'244:forget'='247'
    &'244:export'='248'
    &'250:run'='251'
]

fn _freedas_node_0 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (or (eq $prev_flag '--session') (eq $prev_flag '-S')) {
            return
        }
        elif (eq $prev_flag '--worktree') {
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        elif (or (eq $prev_flag '--model') (eq $prev_flag '-m')) {
            return
        }
        elif (eq $prev_flag '--variant') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--session') {
            return
        }
        elif (eq $eq_flag '--worktree') {
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        elif (eq $eq_flag '--model') {
            return
        }
        elif (eq $eq_flag '--variant') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'run' $cur) {
            edit:complex-candidate 'run' &display='run (Run one task headlessly)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'exec' $cur) {
            edit:complex-candidate 'exec' &display='exec (Run one task headlessly)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'e' $cur) {
            edit:complex-candidate 'e' &display='e (Run one task headlessly)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'review' $cur) {
            edit:complex-candidate 'review' &display='review (Run a non-interactive code review against uncommitted changes, a branch, or a commit)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'resume' $cur) {
            edit:complex-candidate 'resume' &display='resume (Resume a previous interactive session)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'fork' $cur) {
            edit:complex-candidate 'fork' &display='fork (Fork a previous session and open it interactively)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'apply' $cur) {
            edit:complex-candidate 'apply' &display='apply (Apply the latest diff from a session to the working tree)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'a' $cur) {
            edit:complex-candidate 'a' &display='a (Apply the latest diff from a session to the working tree)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'login' $cur) {
            edit:complex-candidate 'login' &display='login (Authenticate with a provider or check login status)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'logout' $cur) {
            edit:complex-candidate 'logout' &display='logout (Remove stored provider credentials)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'features' $cur) {
            edit:complex-candidate 'features' &display='features (Inspect or toggle configuration feature flags)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'archive' $cur) {
            edit:complex-candidate 'archive' &display='archive (Archive a saved session by ID)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'unarchive' $cur) {
            edit:complex-candidate 'unarchive' &display='unarchive (Unarchive a saved session by ID)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'delete' $cur) {
            edit:complex-candidate 'delete' &display='delete (Delete a saved session by ID)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'doctor' $cur) {
            edit:complex-candidate 'doctor' &display='doctor (Diagnose local installation, config, credentials, sandbox, and storage health)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'sandbox' $cur) {
            edit:complex-candidate 'sandbox' &display='sandbox (Run a command inside Freedas''s OS sandbox)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'completion' $cur) {
            edit:complex-candidate 'completion' &display='completion (Generate shell completion scripts (bash, zsh, fish, powershell, elvish))'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'hooks' $cur) {
            edit:complex-candidate 'hooks' &display='hooks (Inspect or test lifecycle hooks (`hooks.json`))'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'execpolicy' $cur) {
            edit:complex-candidate 'execpolicy' &display='execpolicy (Evaluate prefix execution policy rules (`.rules`))'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'attach' $cur) {
            edit:complex-candidate 'attach' &display='attach (Stream live events from a running server)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'pr' $cur) {
            edit:complex-candidate 'pr' &display='pr (Check out a pull request and start)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'session' $cur) {
            edit:complex-candidate 'session' &display='session (Session management)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'export' $cur) {
            edit:complex-candidate 'export' &display='export (Export a session as JSON)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'import' $cur) {
            edit:complex-candidate 'import' &display='import (Import a session JSON file)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'stats' $cur) {
            edit:complex-candidate 'stats' &display='stats (Token and cost statistics)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'sync' $cur) {
            edit:complex-candidate 'sync' &display='sync (Preview or apply import of instruction/skill files)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'agent' $cur) {
            edit:complex-candidate 'agent' &display='agent (Agent management)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'skill' $cur) {
            edit:complex-candidate 'skill' &display='skill (Skill registry)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'mcp' $cur) {
            edit:complex-candidate 'mcp' &display='mcp (MCP server management)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'plugin' $cur) {
            edit:complex-candidate 'plugin' &display='plugin (Plugins)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'models' $cur) {
            edit:complex-candidate 'models' &display='models (List models)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'providers' $cur) {
            edit:complex-candidate 'providers' &display='providers (Provider credentials)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'workspace' $cur) {
            edit:complex-candidate 'workspace' &display='workspace (Workspace selection)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'web' $cur) {
            edit:complex-candidate 'web' &display='web (Start the local web interface)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'serve' $cur) {
            edit:complex-candidate 'serve' &display='serve (Start the headless server)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'acp' $cur) {
            edit:complex-candidate 'acp' &display='acp (Agent Client Protocol server over stdio)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'relay' $cur) {
            edit:complex-candidate 'relay' &display='relay (Remote control relay)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'router' $cur) {
            edit:complex-candidate 'router' &display='router (Router diagnostics)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'memory' $cur) {
            edit:complex-candidate 'memory' &display='memory (Memory management)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'rules' $cur) {
            edit:complex-candidate 'rules' &display='rules (Print instructions for external coding agents invoking freedas)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'bench' $cur) {
            edit:complex-candidate 'bench' &display='bench (Benchmark harness)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'debug' $cur) {
            edit:complex-candidate 'debug' &display='debug (Print data/config/state paths, config layers, or prompt preview)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'upgrade' $cur) {
            edit:complex-candidate 'upgrade' &display='upgrade (Upgrade to the latest version)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'uninstall' $cur) {
            edit:complex-candidate 'uninstall' &display='uninstall (Uninstall)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--continue' $cur) {
        edit:complex-candidate '--continue' &display='--continue (Continue the most recent session in this project)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-c' $cur) {
        edit:complex-candidate '-c' &display='-c (Continue the most recent session in this project)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--session' $cur) {
        edit:complex-candidate '--session' &display='--session (Resume a specific session ID)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-S' $cur) {
        edit:complex-candidate '-S' &display='-S (Resume a specific session ID)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--fork' $cur) {
        edit:complex-candidate '--fork' &display='--fork (Fork the target session before launching the TUI)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--worktree' $cur) {
        edit:complex-candidate '--worktree' &display='--worktree (Run inside a git worktree)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--model' $cur) {
        edit:complex-candidate '--model' &display='--model (Pin the model as `provider/model`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-m' $cur) {
        edit:complex-candidate '-m' &display='-m (Pin the model as `provider/model`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--variant' $cur) {
        edit:complex-candidate '--variant' &display='--variant (Reasoning variant for the model)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--image' $cur) {
        edit:complex-candidate '--image' &display='--image (Image(s) to attach to the initial prompt (png, jpeg, webp, gif))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-i' $cur) {
        edit:complex-candidate '-i' &display='-i (Image(s) to attach to the initial prompt (png, jpeg, webp, gif))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--auto' $cur) {
        edit:complex-candidate '--auto' &display='--auto (Approve permission asks automatically (excludes explicit deny rules))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--dangerously-bypass-approvals-and-sandbox' $cur) {
        edit:complex-candidate '--dangerously-bypass-approvals-and-sandbox' &display='--dangerously-bypass-approvals-and-sandbox (Disable all permission approvals and OS sandbox isolation)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--yolo' $cur) {
        edit:complex-candidate '--yolo' &display='--yolo (Disable all permission approvals and OS sandbox isolation)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--manual' $cur) {
        edit:complex-candidate '--manual' &display='--manual (Prompt before every permissioned action)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--version' $cur) {
        edit:complex-candidate '--version' &display='--version (Print version)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-V' $cur) {
        edit:complex-candidate '-V' &display='-V (Print version)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_1 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (eq $prev_flag '--format') {
            if (str:has-prefix 'json' $cur) {
                edit:complex-candidate 'json'
            }
            if (str:has-prefix 'text' $cur) {
                edit:complex-candidate 'text'
            }
            return
        }
        elif (eq $prev_flag '--color') {
            if (str:has-prefix 'auto' $cur) {
                edit:complex-candidate 'auto'
            }
            if (str:has-prefix 'always' $cur) {
                edit:complex-candidate 'always'
            }
            if (str:has-prefix 'never' $cur) {
                edit:complex-candidate 'never'
            }
            return
        }
        elif (eq $prev_flag '--attach') {
            return
        }
        elif (eq $prev_flag '--title') {
            return
        }
        elif (eq $prev_flag '--worktree') {
            return
        }
        elif (or (eq $prev_flag '--session') (eq $prev_flag '-S')) {
            return
        }
        elif (or (eq $prev_flag '--model') (eq $prev_flag '-m')) {
            return
        }
        elif (eq $prev_flag '--variant') {
            return
        }
        elif (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--format') {
            if (str:has-prefix 'json' $eq_val) {
                var full = $eq_flag'=''json'
                edit:complex-candidate $full &display='json'
            }
            if (str:has-prefix 'text' $eq_val) {
                var full = $eq_flag'=''text'
                edit:complex-candidate $full &display='text'
            }
            return
        }
        elif (eq $eq_flag '--color') {
            if (str:has-prefix 'auto' $eq_val) {
                var full = $eq_flag'=''auto'
                edit:complex-candidate $full &display='auto'
            }
            if (str:has-prefix 'always' $eq_val) {
                var full = $eq_flag'=''always'
                edit:complex-candidate $full &display='always'
            }
            if (str:has-prefix 'never' $eq_val) {
                var full = $eq_flag'=''never'
                edit:complex-candidate $full &display='never'
            }
            return
        }
        elif (eq $eq_flag '--attach') {
            return
        }
        elif (eq $eq_flag '--title') {
            return
        }
        elif (eq $eq_flag '--worktree') {
            return
        }
        elif (eq $eq_flag '--session') {
            return
        }
        elif (eq $eq_flag '--model') {
            return
        }
        elif (eq $eq_flag '--variant') {
            return
        }
        elif (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'resume' $cur) {
            edit:complex-candidate 'resume' &display='resume (Resume a previous session headlessly with a prompt)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'fork' $cur) {
            edit:complex-candidate 'fork' &display='fork (Fork a previous session and send a prompt headlessly)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'review' $cur) {
            edit:complex-candidate 'review' &display='review (Run a non-interactive code review)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (str:has-prefix '--format' $cur) {
        edit:complex-candidate '--format' &display='--format (Output format (`text` or `json`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--json' $cur) {
        edit:complex-candidate '--json' &display='--json (Emit JSON Lines events to stdout (shorthand for `--format json`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--color' $cur) {
        edit:complex-candidate '--color' &display='--color (Colorize terminal output (`auto`, `always`, `never`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--file' $cur) {
        edit:complex-candidate '--file' &display='--file (File(s) to append to the prompt (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-f' $cur) {
        edit:complex-candidate '-f' &display='-f (File(s) to append to the prompt (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--image' $cur) {
        edit:complex-candidate '--image' &display='--image (Image(s) to attach to the prompt (png, jpeg, webp, gif))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-i' $cur) {
        edit:complex-candidate '-i' &display='-i (Image(s) to attach to the prompt (png, jpeg, webp, gif))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--output-schema' $cur) {
        edit:complex-candidate '--output-schema' &display='--output-schema (Path to a JSON Schema file enforcing the final response shape)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--output-last-message' $cur) {
        edit:complex-candidate '--output-last-message' &display='--output-last-message (Write the final assistant message to a file)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-o' $cur) {
        edit:complex-candidate '-o' &display='-o (Write the final assistant message to a file)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--ephemeral' $cur) {
        edit:complex-candidate '--ephemeral' &display='--ephemeral (Run in memory without persisting session files to SQLite)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--skip-git-repo-check' $cur) {
        edit:complex-candidate '--skip-git-repo-check' &display='--skip-git-repo-check (Allow running outside a git repository or trusted directory)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--ignore-user-config' $cur) {
        edit:complex-candidate '--ignore-user-config' &display='--ignore-user-config (Ignore user global config files (auth and DB remain available))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--ignore-rules' $cur) {
        edit:complex-candidate '--ignore-rules' &display='--ignore-rules (Ignore user execpolicy `.rules` files)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--attach' $cur) {
        edit:complex-candidate '--attach' &display='--attach (Attach to a running Freedas server URL instead of running locally)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--title' $cur) {
        edit:complex-candidate '--title' &display='--title (Custom title for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--worktree' $cur) {
        edit:complex-candidate '--worktree' &display='--worktree (Run inside a git worktree (optional branch/worktree name))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--continue' $cur) {
        edit:complex-candidate '--continue' &display='--continue (Continue the most recent session in this project)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-c' $cur) {
        edit:complex-candidate '-c' &display='-c (Continue the most recent session in this project)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--session' $cur) {
        edit:complex-candidate '--session' &display='--session (Resume a specific session ID)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-S' $cur) {
        edit:complex-candidate '-S' &display='-S (Resume a specific session ID)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--fork' $cur) {
        edit:complex-candidate '--fork' &display='--fork (Fork the target session before running)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--model' $cur) {
        edit:complex-candidate '--model' &display='--model (Pin the model as `provider/model`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-m' $cur) {
        edit:complex-candidate '-m' &display='-m (Pin the model as `provider/model`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--variant' $cur) {
        edit:complex-candidate '--variant' &display='--variant (Reasoning variant for the model)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--auto' $cur) {
        edit:complex-candidate '--auto' &display='--auto (Approve permission asks automatically (excludes explicit deny rules))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--dangerously-bypass-approvals-and-sandbox' $cur) {
        edit:complex-candidate '--dangerously-bypass-approvals-and-sandbox' &display='--dangerously-bypass-approvals-and-sandbox (Disable all permission approvals and OS sandbox isolation)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--yolo' $cur) {
        edit:complex-candidate '--yolo' &display='--yolo (Disable all permission approvals and OS sandbox isolation)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--manual' $cur) {
        edit:complex-candidate '--manual' &display='--manual (Prompt before every permissioned action)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_2 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (eq $prev_flag '--format') {
            if (str:has-prefix 'json' $cur) {
                edit:complex-candidate 'json'
            }
            if (str:has-prefix 'text' $cur) {
                edit:complex-candidate 'text'
            }
            return
        }
        elif (eq $prev_flag '--color') {
            if (str:has-prefix 'auto' $cur) {
                edit:complex-candidate 'auto'
            }
            if (str:has-prefix 'always' $cur) {
                edit:complex-candidate 'always'
            }
            if (str:has-prefix 'never' $cur) {
                edit:complex-candidate 'never'
            }
            return
        }
        elif (eq $prev_flag '--title') {
            return
        }
        elif (eq $prev_flag '--worktree') {
            return
        }
        elif (or (eq $prev_flag '--model') (eq $prev_flag '-m')) {
            return
        }
        elif (eq $prev_flag '--variant') {
            return
        }
        elif (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--format') {
            if (str:has-prefix 'json' $eq_val) {
                var full = $eq_flag'=''json'
                edit:complex-candidate $full &display='json'
            }
            if (str:has-prefix 'text' $eq_val) {
                var full = $eq_flag'=''text'
                edit:complex-candidate $full &display='text'
            }
            return
        }
        elif (eq $eq_flag '--color') {
            if (str:has-prefix 'auto' $eq_val) {
                var full = $eq_flag'=''auto'
                edit:complex-candidate $full &display='auto'
            }
            if (str:has-prefix 'always' $eq_val) {
                var full = $eq_flag'=''always'
                edit:complex-candidate $full &display='always'
            }
            if (str:has-prefix 'never' $eq_val) {
                var full = $eq_flag'=''never'
                edit:complex-candidate $full &display='never'
            }
            return
        }
        elif (eq $eq_flag '--title') {
            return
        }
        elif (eq $eq_flag '--worktree') {
            return
        }
        elif (eq $eq_flag '--model') {
            return
        }
        elif (eq $eq_flag '--variant') {
            return
        }
        elif (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--last' $cur) {
        edit:complex-candidate '--last' &display='--last (Resume the most recent session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--all' $cur) {
        edit:complex-candidate '--all' &display='--all (Search across all projects when selecting --last)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--include-non-interactive' $cur) {
        edit:complex-candidate '--include-non-interactive' &display='--include-non-interactive (Include non-interactive and subagent sessions)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--format' $cur) {
        edit:complex-candidate '--format' &display='--format (Output format (`text` or `json`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--json' $cur) {
        edit:complex-candidate '--json' &display='--json (Emit JSON Lines events to stdout (shorthand for `--format json`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--color' $cur) {
        edit:complex-candidate '--color' &display='--color (Colorize terminal output (`auto`, `always`, `never`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--image' $cur) {
        edit:complex-candidate '--image' &display='--image (Image(s) to attach to the prompt (png, jpeg, webp, gif))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-i' $cur) {
        edit:complex-candidate '-i' &display='-i (Image(s) to attach to the prompt (png, jpeg, webp, gif))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--output-schema' $cur) {
        edit:complex-candidate '--output-schema' &display='--output-schema (Path to a JSON Schema file enforcing the final response shape)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--output-last-message' $cur) {
        edit:complex-candidate '--output-last-message' &display='--output-last-message (Write the final assistant message to a file)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-o' $cur) {
        edit:complex-candidate '-o' &display='-o (Write the final assistant message to a file)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--ephemeral' $cur) {
        edit:complex-candidate '--ephemeral' &display='--ephemeral (Run in memory without persisting session files to SQLite)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--skip-git-repo-check' $cur) {
        edit:complex-candidate '--skip-git-repo-check' &display='--skip-git-repo-check (Allow running outside a git repository or trusted directory)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--ignore-user-config' $cur) {
        edit:complex-candidate '--ignore-user-config' &display='--ignore-user-config (Ignore user global config files (auth and DB remain available))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--ignore-rules' $cur) {
        edit:complex-candidate '--ignore-rules' &display='--ignore-rules (Ignore user execpolicy `.rules` files)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--title' $cur) {
        edit:complex-candidate '--title' &display='--title (Custom title for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--worktree' $cur) {
        edit:complex-candidate '--worktree' &display='--worktree (Run inside a git worktree (optional branch/worktree name))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--model' $cur) {
        edit:complex-candidate '--model' &display='--model (Pin the model as `provider/model`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-m' $cur) {
        edit:complex-candidate '-m' &display='-m (Pin the model as `provider/model`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--variant' $cur) {
        edit:complex-candidate '--variant' &display='--variant (Reasoning variant for the model)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--auto' $cur) {
        edit:complex-candidate '--auto' &display='--auto (Approve permission asks automatically (excludes explicit deny rules))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--dangerously-bypass-approvals-and-sandbox' $cur) {
        edit:complex-candidate '--dangerously-bypass-approvals-and-sandbox' &display='--dangerously-bypass-approvals-and-sandbox (Disable all permission approvals and OS sandbox isolation)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--yolo' $cur) {
        edit:complex-candidate '--yolo' &display='--yolo (Disable all permission approvals and OS sandbox isolation)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--manual' $cur) {
        edit:complex-candidate '--manual' &display='--manual (Prompt before every permissioned action)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_3 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (eq $prev_flag '--format') {
            if (str:has-prefix 'json' $cur) {
                edit:complex-candidate 'json'
            }
            if (str:has-prefix 'text' $cur) {
                edit:complex-candidate 'text'
            }
            return
        }
        elif (eq $prev_flag '--color') {
            if (str:has-prefix 'auto' $cur) {
                edit:complex-candidate 'auto'
            }
            if (str:has-prefix 'always' $cur) {
                edit:complex-candidate 'always'
            }
            if (str:has-prefix 'never' $cur) {
                edit:complex-candidate 'never'
            }
            return
        }
        elif (eq $prev_flag '--title') {
            return
        }
        elif (eq $prev_flag '--worktree') {
            return
        }
        elif (or (eq $prev_flag '--model') (eq $prev_flag '-m')) {
            return
        }
        elif (eq $prev_flag '--variant') {
            return
        }
        elif (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--format') {
            if (str:has-prefix 'json' $eq_val) {
                var full = $eq_flag'=''json'
                edit:complex-candidate $full &display='json'
            }
            if (str:has-prefix 'text' $eq_val) {
                var full = $eq_flag'=''text'
                edit:complex-candidate $full &display='text'
            }
            return
        }
        elif (eq $eq_flag '--color') {
            if (str:has-prefix 'auto' $eq_val) {
                var full = $eq_flag'=''auto'
                edit:complex-candidate $full &display='auto'
            }
            if (str:has-prefix 'always' $eq_val) {
                var full = $eq_flag'=''always'
                edit:complex-candidate $full &display='always'
            }
            if (str:has-prefix 'never' $eq_val) {
                var full = $eq_flag'=''never'
                edit:complex-candidate $full &display='never'
            }
            return
        }
        elif (eq $eq_flag '--title') {
            return
        }
        elif (eq $eq_flag '--worktree') {
            return
        }
        elif (eq $eq_flag '--model') {
            return
        }
        elif (eq $eq_flag '--variant') {
            return
        }
        elif (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--last' $cur) {
        edit:complex-candidate '--last' &display='--last (Fork the most recent session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--all' $cur) {
        edit:complex-candidate '--all' &display='--all (Search across all projects when selecting --last)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--include-non-interactive' $cur) {
        edit:complex-candidate '--include-non-interactive' &display='--include-non-interactive (Include non-interactive and subagent sessions)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--format' $cur) {
        edit:complex-candidate '--format' &display='--format (Output format (`text` or `json`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--json' $cur) {
        edit:complex-candidate '--json' &display='--json (Emit JSON Lines events to stdout (shorthand for `--format json`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--color' $cur) {
        edit:complex-candidate '--color' &display='--color (Colorize terminal output (`auto`, `always`, `never`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--image' $cur) {
        edit:complex-candidate '--image' &display='--image (Image(s) to attach to the prompt (png, jpeg, webp, gif))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-i' $cur) {
        edit:complex-candidate '-i' &display='-i (Image(s) to attach to the prompt (png, jpeg, webp, gif))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--output-schema' $cur) {
        edit:complex-candidate '--output-schema' &display='--output-schema (Path to a JSON Schema file enforcing the final response shape)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--output-last-message' $cur) {
        edit:complex-candidate '--output-last-message' &display='--output-last-message (Write the final assistant message to a file)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-o' $cur) {
        edit:complex-candidate '-o' &display='-o (Write the final assistant message to a file)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--ephemeral' $cur) {
        edit:complex-candidate '--ephemeral' &display='--ephemeral (Run in memory without persisting session files to SQLite)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--skip-git-repo-check' $cur) {
        edit:complex-candidate '--skip-git-repo-check' &display='--skip-git-repo-check (Allow running outside a git repository or trusted directory)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--ignore-user-config' $cur) {
        edit:complex-candidate '--ignore-user-config' &display='--ignore-user-config (Ignore user global config files (auth and DB remain available))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--ignore-rules' $cur) {
        edit:complex-candidate '--ignore-rules' &display='--ignore-rules (Ignore user execpolicy `.rules` files)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--title' $cur) {
        edit:complex-candidate '--title' &display='--title (Custom title for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--worktree' $cur) {
        edit:complex-candidate '--worktree' &display='--worktree (Run inside a git worktree (optional branch/worktree name))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--model' $cur) {
        edit:complex-candidate '--model' &display='--model (Pin the model as `provider/model`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-m' $cur) {
        edit:complex-candidate '-m' &display='-m (Pin the model as `provider/model`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--variant' $cur) {
        edit:complex-candidate '--variant' &display='--variant (Reasoning variant for the model)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--auto' $cur) {
        edit:complex-candidate '--auto' &display='--auto (Approve permission asks automatically (excludes explicit deny rules))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--dangerously-bypass-approvals-and-sandbox' $cur) {
        edit:complex-candidate '--dangerously-bypass-approvals-and-sandbox' &display='--dangerously-bypass-approvals-and-sandbox (Disable all permission approvals and OS sandbox isolation)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--yolo' $cur) {
        edit:complex-candidate '--yolo' &display='--yolo (Disable all permission approvals and OS sandbox isolation)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--manual' $cur) {
        edit:complex-candidate '--manual' &display='--manual (Prompt before every permissioned action)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_4 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (eq $prev_flag '--title') {
            return
        }
        elif (eq $prev_flag '--format') {
            if (str:has-prefix 'json' $cur) {
                edit:complex-candidate 'json'
            }
            if (str:has-prefix 'text' $cur) {
                edit:complex-candidate 'text'
            }
            return
        }
        elif (eq $prev_flag '--color') {
            if (str:has-prefix 'auto' $cur) {
                edit:complex-candidate 'auto'
            }
            if (str:has-prefix 'always' $cur) {
                edit:complex-candidate 'always'
            }
            if (str:has-prefix 'never' $cur) {
                edit:complex-candidate 'never'
            }
            return
        }
        elif (eq $prev_flag '--worktree') {
            return
        }
        elif (or (eq $prev_flag '--model') (eq $prev_flag '-m')) {
            return
        }
        elif (eq $prev_flag '--variant') {
            return
        }
        elif (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--title') {
            return
        }
        elif (eq $eq_flag '--format') {
            if (str:has-prefix 'json' $eq_val) {
                var full = $eq_flag'=''json'
                edit:complex-candidate $full &display='json'
            }
            if (str:has-prefix 'text' $eq_val) {
                var full = $eq_flag'=''text'
                edit:complex-candidate $full &display='text'
            }
            return
        }
        elif (eq $eq_flag '--color') {
            if (str:has-prefix 'auto' $eq_val) {
                var full = $eq_flag'=''auto'
                edit:complex-candidate $full &display='auto'
            }
            if (str:has-prefix 'always' $eq_val) {
                var full = $eq_flag'=''always'
                edit:complex-candidate $full &display='always'
            }
            if (str:has-prefix 'never' $eq_val) {
                var full = $eq_flag'=''never'
                edit:complex-candidate $full &display='never'
            }
            return
        }
        elif (eq $eq_flag '--worktree') {
            return
        }
        elif (eq $eq_flag '--model') {
            return
        }
        elif (eq $eq_flag '--variant') {
            return
        }
        elif (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--uncommitted' $cur) {
        edit:complex-candidate '--uncommitted' &display='--uncommitted (Review staged, unstaged, and untracked changes)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--base' $cur) {
        edit:complex-candidate '--base' &display='--base (Review changes against the given base branch)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--commit' $cur) {
        edit:complex-candidate '--commit' &display='--commit (Review the changes introduced by a commit SHA)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--title' $cur) {
        edit:complex-candidate '--title' &display='--title (Optional commit title for context)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--format' $cur) {
        edit:complex-candidate '--format' &display='--format (Output format (`text` or `json`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--json' $cur) {
        edit:complex-candidate '--json' &display='--json (Emit JSON Lines events to stdout (shorthand for `--format json`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--color' $cur) {
        edit:complex-candidate '--color' &display='--color (Colorize terminal output (`auto`, `always`, `never`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--image' $cur) {
        edit:complex-candidate '--image' &display='--image (Image(s) to attach to the prompt (png, jpeg, webp, gif))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-i' $cur) {
        edit:complex-candidate '-i' &display='-i (Image(s) to attach to the prompt (png, jpeg, webp, gif))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--output-schema' $cur) {
        edit:complex-candidate '--output-schema' &display='--output-schema (Path to a JSON Schema file enforcing the final response shape)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--output-last-message' $cur) {
        edit:complex-candidate '--output-last-message' &display='--output-last-message (Write the final assistant message to a file)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-o' $cur) {
        edit:complex-candidate '-o' &display='-o (Write the final assistant message to a file)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--ephemeral' $cur) {
        edit:complex-candidate '--ephemeral' &display='--ephemeral (Run in memory without persisting session files to SQLite)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--skip-git-repo-check' $cur) {
        edit:complex-candidate '--skip-git-repo-check' &display='--skip-git-repo-check (Allow running outside a git repository or trusted directory)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--ignore-user-config' $cur) {
        edit:complex-candidate '--ignore-user-config' &display='--ignore-user-config (Ignore user global config files (auth and DB remain available))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--ignore-rules' $cur) {
        edit:complex-candidate '--ignore-rules' &display='--ignore-rules (Ignore user execpolicy `.rules` files)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--worktree' $cur) {
        edit:complex-candidate '--worktree' &display='--worktree (Run inside a git worktree (optional branch/worktree name))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--model' $cur) {
        edit:complex-candidate '--model' &display='--model (Pin the model as `provider/model`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-m' $cur) {
        edit:complex-candidate '-m' &display='-m (Pin the model as `provider/model`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--variant' $cur) {
        edit:complex-candidate '--variant' &display='--variant (Reasoning variant for the model)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--auto' $cur) {
        edit:complex-candidate '--auto' &display='--auto (Approve permission asks automatically (excludes explicit deny rules))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--dangerously-bypass-approvals-and-sandbox' $cur) {
        edit:complex-candidate '--dangerously-bypass-approvals-and-sandbox' &display='--dangerously-bypass-approvals-and-sandbox (Disable all permission approvals and OS sandbox isolation)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--yolo' $cur) {
        edit:complex-candidate '--yolo' &display='--yolo (Disable all permission approvals and OS sandbox isolation)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--manual' $cur) {
        edit:complex-candidate '--manual' &display='--manual (Prompt before every permissioned action)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_5 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'resume' $cur) {
            edit:complex-candidate 'resume' &display='resume (Resume a previous session headlessly with a prompt)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'fork' $cur) {
            edit:complex-candidate 'fork' &display='fork (Fork a previous session and send a prompt headlessly)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'review' $cur) {
            edit:complex-candidate 'review' &display='review (Run a non-interactive code review)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_6 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_7 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_8 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_9 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_10 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (eq $prev_flag '--title') {
            return
        }
        elif (eq $prev_flag '--format') {
            if (str:has-prefix 'json' $cur) {
                edit:complex-candidate 'json'
            }
            if (str:has-prefix 'text' $cur) {
                edit:complex-candidate 'text'
            }
            return
        }
        elif (eq $prev_flag '--color') {
            if (str:has-prefix 'auto' $cur) {
                edit:complex-candidate 'auto'
            }
            if (str:has-prefix 'always' $cur) {
                edit:complex-candidate 'always'
            }
            if (str:has-prefix 'never' $cur) {
                edit:complex-candidate 'never'
            }
            return
        }
        elif (or (eq $prev_flag '--model') (eq $prev_flag '-m')) {
            return
        }
        elif (eq $prev_flag '--variant') {
            return
        }
        elif (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--title') {
            return
        }
        elif (eq $eq_flag '--format') {
            if (str:has-prefix 'json' $eq_val) {
                var full = $eq_flag'=''json'
                edit:complex-candidate $full &display='json'
            }
            if (str:has-prefix 'text' $eq_val) {
                var full = $eq_flag'=''text'
                edit:complex-candidate $full &display='text'
            }
            return
        }
        elif (eq $eq_flag '--color') {
            if (str:has-prefix 'auto' $eq_val) {
                var full = $eq_flag'=''auto'
                edit:complex-candidate $full &display='auto'
            }
            if (str:has-prefix 'always' $eq_val) {
                var full = $eq_flag'=''always'
                edit:complex-candidate $full &display='always'
            }
            if (str:has-prefix 'never' $eq_val) {
                var full = $eq_flag'=''never'
                edit:complex-candidate $full &display='never'
            }
            return
        }
        elif (eq $eq_flag '--model') {
            return
        }
        elif (eq $eq_flag '--variant') {
            return
        }
        elif (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--uncommitted' $cur) {
        edit:complex-candidate '--uncommitted' &display='--uncommitted (Review staged, unstaged, and untracked changes)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--base' $cur) {
        edit:complex-candidate '--base' &display='--base (Review changes against the given base branch)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--commit' $cur) {
        edit:complex-candidate '--commit' &display='--commit (Review the changes introduced by a commit SHA)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--title' $cur) {
        edit:complex-candidate '--title' &display='--title (Optional commit title for context)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--format' $cur) {
        edit:complex-candidate '--format' &display='--format (Output format (`text` or `json`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--json' $cur) {
        edit:complex-candidate '--json' &display='--json (Emit JSON Lines events to stdout (shorthand for `--format json`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--color' $cur) {
        edit:complex-candidate '--color' &display='--color (Colorize terminal output (`auto`, `always`, `never`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--output-last-message' $cur) {
        edit:complex-candidate '--output-last-message' &display='--output-last-message (Write the final review output to a file)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-o' $cur) {
        edit:complex-candidate '-o' &display='-o (Write the final review output to a file)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--ephemeral' $cur) {
        edit:complex-candidate '--ephemeral' &display='--ephemeral (Run in memory without persisting session files to SQLite)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--model' $cur) {
        edit:complex-candidate '--model' &display='--model (Pin the model as `provider/model`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-m' $cur) {
        edit:complex-candidate '-m' &display='-m (Pin the model as `provider/model`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--variant' $cur) {
        edit:complex-candidate '--variant' &display='--variant (Reasoning variant for the model)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--auto' $cur) {
        edit:complex-candidate '--auto' &display='--auto (Approve permission asks automatically (excludes explicit deny rules))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--dangerously-bypass-approvals-and-sandbox' $cur) {
        edit:complex-candidate '--dangerously-bypass-approvals-and-sandbox' &display='--dangerously-bypass-approvals-and-sandbox (Disable all permission approvals and OS sandbox isolation)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--yolo' $cur) {
        edit:complex-candidate '--yolo' &display='--yolo (Disable all permission approvals and OS sandbox isolation)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--manual' $cur) {
        edit:complex-candidate '--manual' &display='--manual (Prompt before every permissioned action)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_11 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--model') (eq $prev_flag '-m')) {
            return
        }
        elif (eq $prev_flag '--variant') {
            return
        }
        elif (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--model') {
            return
        }
        elif (eq $eq_flag '--variant') {
            return
        }
        elif (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--last' $cur) {
        edit:complex-candidate '--last' &display='--last (Select the most recent session without opening the picker)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--all' $cur) {
        edit:complex-candidate '--all' &display='--all (Include sessions across all projects)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--include-non-interactive' $cur) {
        edit:complex-candidate '--include-non-interactive' &display='--include-non-interactive (Include non-interactive and subagent sessions)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--model' $cur) {
        edit:complex-candidate '--model' &display='--model (Pin the model as `provider/model`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-m' $cur) {
        edit:complex-candidate '-m' &display='-m (Pin the model as `provider/model`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--variant' $cur) {
        edit:complex-candidate '--variant' &display='--variant (Reasoning variant for the model)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--image' $cur) {
        edit:complex-candidate '--image' &display='--image (Image(s) to attach to the initial prompt (png, jpeg, webp, gif))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-i' $cur) {
        edit:complex-candidate '-i' &display='-i (Image(s) to attach to the initial prompt (png, jpeg, webp, gif))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--auto' $cur) {
        edit:complex-candidate '--auto' &display='--auto (Approve permission asks automatically)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--dangerously-bypass-approvals-and-sandbox' $cur) {
        edit:complex-candidate '--dangerously-bypass-approvals-and-sandbox' &display='--dangerously-bypass-approvals-and-sandbox (Disable all permission approvals and OS sandbox isolation)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--yolo' $cur) {
        edit:complex-candidate '--yolo' &display='--yolo (Disable all permission approvals and OS sandbox isolation)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--manual' $cur) {
        edit:complex-candidate '--manual' &display='--manual (Prompt before every permissioned action)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_12 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--model') (eq $prev_flag '-m')) {
            return
        }
        elif (eq $prev_flag '--variant') {
            return
        }
        elif (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--model') {
            return
        }
        elif (eq $eq_flag '--variant') {
            return
        }
        elif (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--last' $cur) {
        edit:complex-candidate '--last' &display='--last (Select the most recent session without opening the picker)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--all' $cur) {
        edit:complex-candidate '--all' &display='--all (Include sessions across all projects)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--include-non-interactive' $cur) {
        edit:complex-candidate '--include-non-interactive' &display='--include-non-interactive (Include non-interactive and subagent sessions)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--model' $cur) {
        edit:complex-candidate '--model' &display='--model (Pin the model as `provider/model`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-m' $cur) {
        edit:complex-candidate '-m' &display='-m (Pin the model as `provider/model`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--variant' $cur) {
        edit:complex-candidate '--variant' &display='--variant (Reasoning variant for the model)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--image' $cur) {
        edit:complex-candidate '--image' &display='--image (Image(s) to attach to the initial prompt (png, jpeg, webp, gif))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-i' $cur) {
        edit:complex-candidate '-i' &display='-i (Image(s) to attach to the initial prompt (png, jpeg, webp, gif))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--auto' $cur) {
        edit:complex-candidate '--auto' &display='--auto (Approve permission asks automatically)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--dangerously-bypass-approvals-and-sandbox' $cur) {
        edit:complex-candidate '--dangerously-bypass-approvals-and-sandbox' &display='--dangerously-bypass-approvals-and-sandbox (Disable all permission approvals and OS sandbox isolation)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--yolo' $cur) {
        edit:complex-candidate '--yolo' &display='--yolo (Disable all permission approvals and OS sandbox isolation)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--manual' $cur) {
        edit:complex-candidate '--manual' &display='--manual (Prompt before every permissioned action)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_13 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--check' $cur) {
        edit:complex-candidate '--check' &display='--check (Check whether the diff applies cleanly without modifying files)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--3way' $cur) {
        edit:complex-candidate '--3way' &display='--3way (Allow 3-way merge when applying conflicting hunks)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_14 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'status' $cur) {
            edit:complex-candidate 'status' &display='status (Show current authentication status)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (str:has-prefix '--with-api-key' $cur) {
        edit:complex-candidate '--with-api-key' &display='--with-api-key (Read API key from stdin when piped, or prompt masked on a TTY)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--device-auth' $cur) {
        edit:complex-candidate '--device-auth' &display='--device-auth (Use OAuth device-code authorization flow when supported)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_15 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_16 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'status' $cur) {
            edit:complex-candidate 'status' &display='status (Show current authentication status)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_17 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_18 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_19 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_20 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list' &display='list (List known feature toggles and their effective state)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'enable' $cur) {
            edit:complex-candidate 'enable' &display='enable (Enable a feature toggle in config)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'disable' $cur) {
            edit:complex-candidate 'disable' &display='disable (Disable a feature toggle in config)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_21 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--json' $cur) {
        edit:complex-candidate '--json'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_22 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--project' $cur) {
        edit:complex-candidate '--project' &display='--project (Update project config instead of global user config)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_23 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--project' $cur) {
        edit:complex-candidate '--project' &display='--project (Update project config instead of global user config)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_24 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list' &display='list (List known feature toggles and their effective state)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'enable' $cur) {
            edit:complex-candidate 'enable' &display='enable (Enable a feature toggle in config)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'disable' $cur) {
            edit:complex-candidate 'disable' &display='disable (Disable a feature toggle in config)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_25 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_26 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_27 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_28 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_29 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_30 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_31 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--yes' $cur) {
        edit:complex-candidate '--yes' &display='--yes (Skip interactive confirmation)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-y' $cur) {
        edit:complex-candidate '-y' &display='-y (Skip interactive confirmation)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_32 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--json' $cur) {
        edit:complex-candidate '--json'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--summary' $cur) {
        edit:complex-candidate '--summary'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_33 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (eq $prev_flag '--mode') {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--mode') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--mode' $cur) {
        edit:complex-candidate '--mode' &display='--mode (Sandbox posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--network' $cur) {
        edit:complex-candidate '--network' &display='--network (Network posture: deny or allow)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--print-profile' $cur) {
        edit:complex-candidate '--print-profile' &display='--print-profile (Print the generated sandbox policy instead of executing)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_34 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--bin-name' $cur) {
        edit:complex-candidate '--bin-name' &display='--bin-name (Binary name(s) to register completions for (defaults to `freedas`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_35 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--target' $cur) {
        edit:complex-candidate '--target'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--json' $cur) {
        edit:complex-candidate '--json'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_36 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'check' $cur) {
            edit:complex-candidate 'check' &display='check (Check how loaded `.rules` evaluate a command)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_37 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--rules' $cur) {
        edit:complex-candidate '--rules' &display='--rules (Additional `.rules` file(s) to evaluate (repeatable; skips default project/user rules if supplied))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-r' $cur) {
        edit:complex-candidate '-r' &display='-r (Additional `.rules` file(s) to evaluate (repeatable; skips default project/user rules if supplied))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--json' $cur) {
        edit:complex-candidate '--json'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_38 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'check' $cur) {
            edit:complex-candidate 'check' &display='check (Check how loaded `.rules` evaluate a command)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_39 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_40 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_41 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--session') (eq $prev_flag '-S')) {
            return
        }
        elif (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--session') {
            return
        }
        elif (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--continue' $cur) {
        edit:complex-candidate '--continue' &display='--continue (Continue the most recent root session on the server)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-c' $cur) {
        edit:complex-candidate '-c' &display='-c (Continue the most recent root session on the server)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--session' $cur) {
        edit:complex-candidate '--session' &display='--session (Filter events to a specific session ID on the server)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-S' $cur) {
        edit:complex-candidate '-S' &display='-S (Filter events to a specific session ID on the server)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_42 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_43 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list' &display='list (List saved sessions for the current project)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'delete' $cur) {
            edit:complex-candidate 'delete' &display='delete (Permanently delete a session by ID)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'archive' $cur) {
            edit:complex-candidate 'archive' &display='archive (Archive a session by ID)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'unarchive' $cur) {
            edit:complex-candidate 'unarchive' &display='unarchive (Unarchive a session by ID)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'fork' $cur) {
            edit:complex-candidate 'fork' &display='fork (Fork an existing session into a new session)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'rename' $cur) {
            edit:complex-candidate 'rename' &display='rename (Rename a session''s title)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_44 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--all' $cur) {
        edit:complex-candidate '--all' &display='--all (Include archived sessions)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--archived' $cur) {
        edit:complex-candidate '--archived' &display='--archived (Show only archived sessions)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--json' $cur) {
        edit:complex-candidate '--json' &display='--json (Emit sessions as JSON)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_45 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_46 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_47 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_48 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--at' $cur) {
        edit:complex-candidate '--at' &display='--at (Optional message ID to fork at)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_49 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_50 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list' &display='list (List saved sessions for the current project)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'delete' $cur) {
            edit:complex-candidate 'delete' &display='delete (Permanently delete a session by ID)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'archive' $cur) {
            edit:complex-candidate 'archive' &display='archive (Archive a session by ID)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'unarchive' $cur) {
            edit:complex-candidate 'unarchive' &display='unarchive (Unarchive a session by ID)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'fork' $cur) {
            edit:complex-candidate 'fork' &display='fork (Fork an existing session into a new session)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'rename' $cur) {
            edit:complex-candidate 'rename' &display='rename (Rename a session''s title)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_51 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_52 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_53 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_54 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_55 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_56 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_57 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_58 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--unsanitized' $cur) {
        edit:complex-candidate '--unsanitized' &display='--unsanitized (Disable secret/home-path redaction (raw backup; default sanitizes))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--output' $cur) {
        edit:complex-candidate '--output'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_59 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_60 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--days' $cur) {
        edit:complex-candidate '--days' &display='--days (Filter to usage within the last N days)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--tools' $cur) {
        edit:complex-candidate '--tools' &display='--tools (List tool call counts and cumulative duration)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--models' $cur) {
        edit:complex-candidate '--models' &display='--models (Group by recorded model with 6-decimal cost)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--project' $cur) {
        edit:complex-candidate '--project' &display='--project (Filter to one project path or directory)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--quota' $cur) {
        edit:complex-candidate '--quota' &display='--quota (Show rolling 5h and 7d quota windows and configured caps)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--json' $cur) {
        edit:complex-candidate '--json' &display='--json (Emit machine-readable JSON output)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_61 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--json' $cur) {
        edit:complex-candidate '--json'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--dir' $cur) {
        edit:complex-candidate '--dir'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--memory' $cur) {
        edit:complex-candidate '--memory'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--global' $cur) {
        edit:complex-candidate '--global' &display='--global (Store imported memories globally (user scope) instead of the current project)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_62 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'create' $cur) {
            edit:complex-candidate 'create'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_63 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (eq $prev_flag '--mode') {
            if (str:has-prefix 'primary' $cur) {
                edit:complex-candidate 'primary'
            }
            if (str:has-prefix 'subagent' $cur) {
                edit:complex-candidate 'subagent'
            }
            if (str:has-prefix 'all' $cur) {
                edit:complex-candidate 'all'
            }
            return
        }
        elif (eq $prev_flag '--model') {
            return
        }
        elif (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--mode') {
            if (str:has-prefix 'primary' $eq_val) {
                var full = $eq_flag'=''primary'
                edit:complex-candidate $full &display='primary'
            }
            if (str:has-prefix 'subagent' $eq_val) {
                var full = $eq_flag'=''subagent'
                edit:complex-candidate $full &display='subagent'
            }
            if (str:has-prefix 'all' $eq_val) {
                var full = $eq_flag'=''all'
                edit:complex-candidate $full &display='all'
            }
            return
        }
        elif (eq $eq_flag '--model') {
            return
        }
        elif (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--global' $cur) {
        edit:complex-candidate '--global'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--id' $cur) {
        edit:complex-candidate '--id'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--description' $cur) {
        edit:complex-candidate '--description'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--mode' $cur) {
        edit:complex-candidate '--mode'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--model' $cur) {
        edit:complex-candidate '--model'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--permission' $cur) {
        edit:complex-candidate '--permission' &display='--permission (Extra rule as `action:resource=effect` (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_64 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_65 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'create' $cur) {
            edit:complex-candidate 'create'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_66 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_67 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_68 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_69 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'push' $cur) {
            edit:complex-candidate 'push'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'pull' $cur) {
            edit:complex-candidate 'pull'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'forget' $cur) {
            edit:complex-candidate 'forget'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_70 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--local' $cur) {
        edit:complex-candidate '--local'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--auto' $cur) {
        edit:complex-candidate '--auto'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_71 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--dir' $cur) {
        edit:complex-candidate '--dir'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_72 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--global' $cur) {
        edit:complex-candidate '--global'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--force' $cur) {
        edit:complex-candidate '--force'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_73 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_74 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'push' $cur) {
            edit:complex-candidate 'push'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'pull' $cur) {
            edit:complex-candidate 'pull'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'forget' $cur) {
            edit:complex-candidate 'forget'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_75 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_76 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_77 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_78 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_79 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_80 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list' &display='list (List configured MCP servers)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'get' $cur) {
            edit:complex-candidate 'get' &display='get (Show details for one configured MCP server)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'add' $cur) {
            edit:complex-candidate 'add' &display='add (Add an MCP server entry to config)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'remove' $cur) {
            edit:complex-candidate 'remove' &display='remove (Remove an MCP server entry from config)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'auth' $cur) {
            edit:complex-candidate 'auth' &display='auth (Authenticate with an MCP server)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'login' $cur) {
            edit:complex-candidate 'login' &display='login (Authenticate with an MCP server)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'logout' $cur) {
            edit:complex-candidate 'logout' &display='logout (Remove stored credentials for an MCP server)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'debug' $cur) {
            edit:complex-candidate 'debug' &display='debug (Connect to an MCP server and list its tools and prompts)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_81 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--json' $cur) {
        edit:complex-candidate '--json'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_82 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--json' $cur) {
        edit:complex-candidate '--json'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_83 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--url' $cur) {
        edit:complex-candidate '--url'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--env' $cur) {
        edit:complex-candidate '--env' &display='--env (Environment variables for stdio servers (`KEY=VAL`, repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--bearer-token-env-var' $cur) {
        edit:complex-candidate '--bearer-token-env-var' &display='--bearer-token-env-var (Env var holding a bearer token for HTTP servers)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--global' $cur) {
        edit:complex-candidate '--global' &display='--global (Write to user global config instead of project config)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_84 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--global' $cur) {
        edit:complex-candidate '--global' &display='--global (Remove from user global config instead of project config)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_85 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--oauth-client-id' $cur) {
        edit:complex-candidate '--oauth-client-id'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oauth-client-secret' $cur) {
        edit:complex-candidate '--oauth-client-secret'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--scopes' $cur) {
        edit:complex-candidate '--scopes'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-browser' $cur) {
        edit:complex-candidate '--no-browser'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--device-auth' $cur) {
        edit:complex-candidate '--device-auth'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_86 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_87 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_88 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list' &display='list (List configured MCP servers)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'get' $cur) {
            edit:complex-candidate 'get' &display='get (Show details for one configured MCP server)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'add' $cur) {
            edit:complex-candidate 'add' &display='add (Add an MCP server entry to config)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'remove' $cur) {
            edit:complex-candidate 'remove' &display='remove (Remove an MCP server entry from config)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'auth' $cur) {
            edit:complex-candidate 'auth' &display='auth (Authenticate with an MCP server)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'logout' $cur) {
            edit:complex-candidate 'logout' &display='logout (Remove stored credentials for an MCP server)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'debug' $cur) {
            edit:complex-candidate 'debug' &display='debug (Connect to an MCP server and list its tools and prompts)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_89 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_90 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_91 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_92 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_93 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_94 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_95 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_96 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_97 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'remove' $cur) {
            edit:complex-candidate 'remove'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'update' $cur) {
            edit:complex-candidate 'update'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (str:has-prefix '--global' $cur) {
        edit:complex-candidate '--global'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_98 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_99 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_100 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_101 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'remove' $cur) {
            edit:complex-candidate 'remove'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'update' $cur) {
            edit:complex-candidate 'update'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_102 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_103 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_104 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_105 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_106 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--json' $cur) {
        edit:complex-candidate '--json'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_107 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'login' $cur) {
            edit:complex-candidate 'login'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'logout' $cur) {
            edit:complex-candidate 'logout'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_108 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--with-api-key' $cur) {
        edit:complex-candidate '--with-api-key' &display='--with-api-key (Read API key from stdin when piped, or prompt masked on a TTY)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--device-auth' $cur) {
        edit:complex-candidate '--device-auth' &display='--device-auth (Use OAuth device-code authorization flow when supported)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_109 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--json' $cur) {
        edit:complex-candidate '--json'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_110 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_111 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'login' $cur) {
            edit:complex-candidate 'login'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'logout' $cur) {
            edit:complex-candidate 'logout'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_112 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_113 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_114 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_115 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_116 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'use' $cur) {
            edit:complex-candidate 'use'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_117 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_118 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_119 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'use' $cur) {
            edit:complex-candidate 'use'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_120 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_121 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_122 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_123 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--port' $cur) {
        edit:complex-candidate '--port'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_124 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--port' $cur) {
        edit:complex-candidate '--port'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--hostname' $cur) {
        edit:complex-candidate '--hostname'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cors' $cur) {
        edit:complex-candidate '--cors'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--allow-remote' $cur) {
        edit:complex-candidate '--allow-remote' &display='--allow-remote (Bind a non-loopback address. Requires FREEDAS_SERVER_TOKEN)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_125 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_126 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'start' $cur) {
            edit:complex-candidate 'start'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'stop' $cur) {
            edit:complex-candidate 'stop'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'share' $cur) {
            edit:complex-candidate 'share'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'unshare' $cur) {
            edit:complex-candidate 'unshare'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'status' $cur) {
            edit:complex-candidate 'status'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_127 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--foreground' $cur) {
        edit:complex-candidate '--foreground'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_128 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_129 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_130 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_131 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_132 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'start' $cur) {
            edit:complex-candidate 'start'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'stop' $cur) {
            edit:complex-candidate 'stop'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'share' $cur) {
            edit:complex-candidate 'share'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'unshare' $cur) {
            edit:complex-candidate 'unshare'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'status' $cur) {
            edit:complex-candidate 'status'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_133 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_134 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_135 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_136 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_137 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_138 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_139 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'explain' $cur) {
            edit:complex-candidate 'explain'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'stats' $cur) {
            edit:complex-candidate 'stats'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_140 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--last' $cur) {
        edit:complex-candidate '--last'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_141 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_142 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'explain' $cur) {
            edit:complex-candidate 'explain'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'stats' $cur) {
            edit:complex-candidate 'stats'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_143 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_144 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_145 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_146 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'show' $cur) {
            edit:complex-candidate 'show'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'forget' $cur) {
            edit:complex-candidate 'forget'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'export' $cur) {
            edit:complex-candidate 'export'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_147 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--global' $cur) {
        edit:complex-candidate '--global' &display='--global (Include every project''s memories, not just this project''s)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_148 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--global' $cur) {
        edit:complex-candidate '--global'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_149 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--global' $cur) {
        edit:complex-candidate '--global'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_150 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_151 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'show' $cur) {
            edit:complex-candidate 'show'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'forget' $cur) {
            edit:complex-candidate 'forget'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'export' $cur) {
            edit:complex-candidate 'export'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_152 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_153 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_154 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_155 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_156 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_157 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_158 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'run' $cur) {
            edit:complex-candidate 'run'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_159 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (eq $prev_flag '--router') {
            if (str:has-prefix 'static' $cur) {
                edit:complex-candidate 'static'
            }
            if (str:has-prefix 'learned' $cur) {
                edit:complex-candidate 'learned'
            }
            if (str:has-prefix 'off' $cur) {
                edit:complex-candidate 'off'
            }
            return
        }
        elif (eq $prev_flag '--model') {
            return
        }
        elif (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--router') {
            if (str:has-prefix 'static' $eq_val) {
                var full = $eq_flag'=''static'
                edit:complex-candidate $full &display='static'
            }
            if (str:has-prefix 'learned' $eq_val) {
                var full = $eq_flag'=''learned'
                edit:complex-candidate $full &display='learned'
            }
            if (str:has-prefix 'off' $eq_val) {
                var full = $eq_flag'=''off'
                edit:complex-candidate $full &display='off'
            }
            return
        }
        elif (eq $eq_flag '--model') {
            return
        }
        elif (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--suite' $cur) {
        edit:complex-candidate '--suite'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--repeat' $cur) {
        edit:complex-candidate '--repeat'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--router' $cur) {
        edit:complex-candidate '--router'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--model' $cur) {
        edit:complex-candidate '--model'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--json' $cur) {
        edit:complex-candidate '--json'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_160 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'run' $cur) {
            edit:complex-candidate 'run'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_161 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_162 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_163 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'paths' $cur) {
            edit:complex-candidate 'paths'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'config' $cur) {
            edit:complex-candidate 'config'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'prompt' $cur) {
            edit:complex-candidate 'prompt'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'layers' $cur) {
            edit:complex-candidate 'layers'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'db' $cur) {
            edit:complex-candidate 'db'
            set matched = (+ $matched 1)
        }
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_164 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_165 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        if (or (eq $prev_flag '--profile') (eq $prev_flag '-p')) {
            return
        }
        elif (or (eq $prev_flag '--config') (eq $prev_flag '--set')) {
            return
        }
        elif (or (eq $prev_flag '--sandbox') (eq $prev_flag '-s')) {
            if (str:has-prefix 'read-only' $cur) {
                edit:complex-candidate 'read-only'
            }
            if (str:has-prefix 'workspace-write' $cur) {
                edit:complex-candidate 'workspace-write'
            }
            if (str:has-prefix 'full-access' $cur) {
                edit:complex-candidate 'full-access'
            }
            return
        }
        elif (eq $prev_flag '--local-provider') {
            if (str:has-prefix 'ollama' $cur) {
                edit:complex-candidate 'ollama'
            }
            if (str:has-prefix 'lmstudio' $cur) {
                edit:complex-candidate 'lmstudio'
            }
            if (str:has-prefix 'lm-studio' $cur) {
                edit:complex-candidate 'lm-studio'
            }
            return
        }
        elif (eq $prev_flag '--agent') {
            return
        }
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        if (eq $eq_flag '--profile') {
            return
        }
        elif (or (eq $eq_flag '--config') (eq $eq_flag '--set')) {
            return
        }
        elif (eq $eq_flag '--sandbox') {
            if (str:has-prefix 'read-only' $eq_val) {
                var full = $eq_flag'=''read-only'
                edit:complex-candidate $full &display='read-only'
            }
            if (str:has-prefix 'workspace-write' $eq_val) {
                var full = $eq_flag'=''workspace-write'
                edit:complex-candidate $full &display='workspace-write'
            }
            if (str:has-prefix 'full-access' $eq_val) {
                var full = $eq_flag'=''full-access'
                edit:complex-candidate $full &display='full-access'
            }
            return
        }
        elif (eq $eq_flag '--local-provider') {
            if (str:has-prefix 'ollama' $eq_val) {
                var full = $eq_flag'=''ollama'
                edit:complex-candidate $full &display='ollama'
            }
            if (str:has-prefix 'lmstudio' $eq_val) {
                var full = $eq_flag'=''lmstudio'
                edit:complex-candidate $full &display='lmstudio'
            }
            if (str:has-prefix 'lm-studio' $eq_val) {
                var full = $eq_flag'=''lm-studio'
                edit:complex-candidate $full &display='lm-studio'
            }
            return
        }
        elif (eq $eq_flag '--agent') {
            return
        }
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (str:has-prefix '--keep-config' $cur) {
        edit:complex-candidate '--keep-config'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--keep-data' $cur) {
        edit:complex-candidate '--keep-data'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--yes' $cur) {
        edit:complex-candidate '--yes' &display='--yes (Delete without the interactive confirmation)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--cd' $cur) {
        edit:complex-candidate '--cd' &display='--cd (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-C' $cur) {
        edit:complex-candidate '-C' &display='-C (Working directory override)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--profile' $cur) {
        edit:complex-candidate '--profile' &display='--profile (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-p' $cur) {
        edit:complex-candidate '-p' &display='-p (Named configuration profile from freedas.jsonc)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--config' $cur) {
        edit:complex-candidate '--config' &display='--config (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--set' $cur) {
        edit:complex-candidate '--set' &display='--set (Inline config override as `key=value` (repeatable, dot-separated paths))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--sandbox' $cur) {
        edit:complex-candidate '--sandbox' &display='--sandbox (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-s' $cur) {
        edit:complex-candidate '-s' &display='-s (Sandbox filesystem posture: read-only, workspace-write, or full-access)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--add-dir' $cur) {
        edit:complex-candidate '--add-dir' &display='--add-dir (Extra writable directory for the sandbox (repeatable))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--full-auto' $cur) {
        edit:complex-candidate '--full-auto' &display='--full-auto (Convenience alias for `--auto --sandbox workspace-write`)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--no-alt-screen' $cur) {
        edit:complex-candidate '--no-alt-screen' &display='--no-alt-screen (Disable alternate screen buffer in the TUI (inline viewport))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--oss' $cur) {
        edit:complex-candidate '--oss' &display='--oss (Use a local open-weight model server (Ollama or LM Studio))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--local-provider' $cur) {
        edit:complex-candidate '--local-provider' &display='--local-provider (Select local open-weight provider (`ollama` or `lmstudio`))'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--strict-config' $cur) {
        edit:complex-candidate '--strict-config' &display='--strict-config (Fail when config files or overrides contain unknown keys)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--agent' $cur) {
        edit:complex-candidate '--agent' &display='--agent (Primary agent for the session)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '--help' $cur) {
        edit:complex-candidate '--help' &display='--help (Print help)'
        set matched = (+ $matched 1)
    }
    if (str:has-prefix '-h' $cur) {
        edit:complex-candidate '-h' &display='-h (Print help)'
        set matched = (+ $matched 1)
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_166 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'run' $cur) {
            edit:complex-candidate 'run' &display='run (Run one task headlessly)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'review' $cur) {
            edit:complex-candidate 'review' &display='review (Run a non-interactive code review against uncommitted changes, a branch, or a commit)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'resume' $cur) {
            edit:complex-candidate 'resume' &display='resume (Resume a previous interactive session)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'fork' $cur) {
            edit:complex-candidate 'fork' &display='fork (Fork a previous session and open it interactively)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'apply' $cur) {
            edit:complex-candidate 'apply' &display='apply (Apply the latest diff from a session to the working tree)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'login' $cur) {
            edit:complex-candidate 'login' &display='login (Authenticate with a provider or check login status)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'logout' $cur) {
            edit:complex-candidate 'logout' &display='logout (Remove stored provider credentials)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'features' $cur) {
            edit:complex-candidate 'features' &display='features (Inspect or toggle configuration feature flags)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'archive' $cur) {
            edit:complex-candidate 'archive' &display='archive (Archive a saved session by ID)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'unarchive' $cur) {
            edit:complex-candidate 'unarchive' &display='unarchive (Unarchive a saved session by ID)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'delete' $cur) {
            edit:complex-candidate 'delete' &display='delete (Delete a saved session by ID)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'doctor' $cur) {
            edit:complex-candidate 'doctor' &display='doctor (Diagnose local installation, config, credentials, sandbox, and storage health)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'sandbox' $cur) {
            edit:complex-candidate 'sandbox' &display='sandbox (Run a command inside Freedas''s OS sandbox)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'completion' $cur) {
            edit:complex-candidate 'completion' &display='completion (Generate shell completion scripts (bash, zsh, fish, powershell, elvish))'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'hooks' $cur) {
            edit:complex-candidate 'hooks' &display='hooks (Inspect or test lifecycle hooks (`hooks.json`))'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'execpolicy' $cur) {
            edit:complex-candidate 'execpolicy' &display='execpolicy (Evaluate prefix execution policy rules (`.rules`))'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'attach' $cur) {
            edit:complex-candidate 'attach' &display='attach (Stream live events from a running server)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'pr' $cur) {
            edit:complex-candidate 'pr' &display='pr (Check out a pull request and start)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'session' $cur) {
            edit:complex-candidate 'session' &display='session (Session management)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'export' $cur) {
            edit:complex-candidate 'export' &display='export (Export a session as JSON)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'import' $cur) {
            edit:complex-candidate 'import' &display='import (Import a session JSON file)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'stats' $cur) {
            edit:complex-candidate 'stats' &display='stats (Token and cost statistics)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'sync' $cur) {
            edit:complex-candidate 'sync' &display='sync (Preview or apply import of instruction/skill files)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'agent' $cur) {
            edit:complex-candidate 'agent' &display='agent (Agent management)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'skill' $cur) {
            edit:complex-candidate 'skill' &display='skill (Skill registry)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'mcp' $cur) {
            edit:complex-candidate 'mcp' &display='mcp (MCP server management)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'plugin' $cur) {
            edit:complex-candidate 'plugin' &display='plugin (Plugins)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'models' $cur) {
            edit:complex-candidate 'models' &display='models (List models)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'providers' $cur) {
            edit:complex-candidate 'providers' &display='providers (Provider credentials)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'workspace' $cur) {
            edit:complex-candidate 'workspace' &display='workspace (Workspace selection)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'web' $cur) {
            edit:complex-candidate 'web' &display='web (Start the local web interface)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'serve' $cur) {
            edit:complex-candidate 'serve' &display='serve (Start the headless server)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'acp' $cur) {
            edit:complex-candidate 'acp' &display='acp (Agent Client Protocol server over stdio)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'relay' $cur) {
            edit:complex-candidate 'relay' &display='relay (Remote control relay)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'router' $cur) {
            edit:complex-candidate 'router' &display='router (Router diagnostics)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'memory' $cur) {
            edit:complex-candidate 'memory' &display='memory (Memory management)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'rules' $cur) {
            edit:complex-candidate 'rules' &display='rules (Print instructions for external coding agents invoking freedas)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'bench' $cur) {
            edit:complex-candidate 'bench' &display='bench (Benchmark harness)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'debug' $cur) {
            edit:complex-candidate 'debug' &display='debug (Print data/config/state paths, config layers, or prompt preview)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'upgrade' $cur) {
            edit:complex-candidate 'upgrade' &display='upgrade (Upgrade to the latest version)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'uninstall' $cur) {
            edit:complex-candidate 'uninstall' &display='uninstall (Uninstall)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'help' $cur) {
            edit:complex-candidate 'help' &display='help (Print this message or the help of the given subcommand(s))'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_167 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'resume' $cur) {
            edit:complex-candidate 'resume' &display='resume (Resume a previous session headlessly with a prompt)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'fork' $cur) {
            edit:complex-candidate 'fork' &display='fork (Fork a previous session and send a prompt headlessly)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'review' $cur) {
            edit:complex-candidate 'review' &display='review (Run a non-interactive code review)'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_168 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_169 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_170 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_171 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_172 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_173 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_174 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_175 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'status' $cur) {
            edit:complex-candidate 'status' &display='status (Show current authentication status)'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_176 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_177 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_178 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list' &display='list (List known feature toggles and their effective state)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'enable' $cur) {
            edit:complex-candidate 'enable' &display='enable (Enable a feature toggle in config)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'disable' $cur) {
            edit:complex-candidate 'disable' &display='disable (Disable a feature toggle in config)'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_179 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_180 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_181 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_182 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_183 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_184 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_185 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_186 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_187 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_188 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_189 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'check' $cur) {
            edit:complex-candidate 'check' &display='check (Check how loaded `.rules` evaluate a command)'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_190 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_191 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_192 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_193 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list' &display='list (List saved sessions for the current project)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'delete' $cur) {
            edit:complex-candidate 'delete' &display='delete (Permanently delete a session by ID)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'archive' $cur) {
            edit:complex-candidate 'archive' &display='archive (Archive a session by ID)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'unarchive' $cur) {
            edit:complex-candidate 'unarchive' &display='unarchive (Unarchive a session by ID)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'fork' $cur) {
            edit:complex-candidate 'fork' &display='fork (Fork an existing session into a new session)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'rename' $cur) {
            edit:complex-candidate 'rename' &display='rename (Rename a session''s title)'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_194 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_195 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_196 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_197 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_198 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_199 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_200 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_201 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_202 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_203 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_204 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'create' $cur) {
            edit:complex-candidate 'create'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_205 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_206 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_207 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'push' $cur) {
            edit:complex-candidate 'push'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'pull' $cur) {
            edit:complex-candidate 'pull'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'forget' $cur) {
            edit:complex-candidate 'forget'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_208 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_209 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_210 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_211 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_212 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list' &display='list (List configured MCP servers)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'get' $cur) {
            edit:complex-candidate 'get' &display='get (Show details for one configured MCP server)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'add' $cur) {
            edit:complex-candidate 'add' &display='add (Add an MCP server entry to config)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'remove' $cur) {
            edit:complex-candidate 'remove' &display='remove (Remove an MCP server entry from config)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'auth' $cur) {
            edit:complex-candidate 'auth' &display='auth (Authenticate with an MCP server)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'logout' $cur) {
            edit:complex-candidate 'logout' &display='logout (Remove stored credentials for an MCP server)'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'debug' $cur) {
            edit:complex-candidate 'debug' &display='debug (Connect to an MCP server and list its tools and prompts)'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_213 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_214 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_215 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_216 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_217 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_218 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_219 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_220 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'remove' $cur) {
            edit:complex-candidate 'remove'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'update' $cur) {
            edit:complex-candidate 'update'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_221 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_222 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_223 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_224 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_225 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'login' $cur) {
            edit:complex-candidate 'login'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'logout' $cur) {
            edit:complex-candidate 'logout'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_226 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_227 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_228 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_229 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'use' $cur) {
            edit:complex-candidate 'use'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_230 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_231 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_232 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_233 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_234 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_235 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'start' $cur) {
            edit:complex-candidate 'start'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'stop' $cur) {
            edit:complex-candidate 'stop'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'share' $cur) {
            edit:complex-candidate 'share'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'unshare' $cur) {
            edit:complex-candidate 'unshare'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'status' $cur) {
            edit:complex-candidate 'status'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_236 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_237 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_238 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_239 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_240 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_241 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'explain' $cur) {
            edit:complex-candidate 'explain'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'stats' $cur) {
            edit:complex-candidate 'stats'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_242 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_243 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_244 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'list' $cur) {
            edit:complex-candidate 'list'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'show' $cur) {
            edit:complex-candidate 'show'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'forget' $cur) {
            edit:complex-candidate 'forget'
            set matched = (+ $matched 1)
        }
        if (str:has-prefix 'export' $cur) {
            edit:complex-candidate 'export'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_245 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_246 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_247 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_248 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_249 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_250 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
        if (str:has-prefix 'run' $cur) {
            edit:complex-candidate 'run'
            set matched = (+ $matched 1)
        }
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_251 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_252 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_253 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_254 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

fn _freedas_node_255 {|cur prev_flag eq_flag eq_val|
    if (not (eq $prev_flag '')) {
        edit:complete-filename $cur
        return
    }
    if (not (eq $eq_flag '')) {
        return
    }
    var matched = 0
    if (not (str:has-prefix $cur '-')) {
    }
    if (eq $matched 0) {
        edit:complete-filename $cur
    }
}

var _freedas_dispatch = [
    &'0'=$_freedas_node_0~
    &'1'=$_freedas_node_1~
    &'2'=$_freedas_node_2~
    &'3'=$_freedas_node_3~
    &'4'=$_freedas_node_4~
    &'5'=$_freedas_node_5~
    &'6'=$_freedas_node_6~
    &'7'=$_freedas_node_7~
    &'8'=$_freedas_node_8~
    &'9'=$_freedas_node_9~
    &'10'=$_freedas_node_10~
    &'11'=$_freedas_node_11~
    &'12'=$_freedas_node_12~
    &'13'=$_freedas_node_13~
    &'14'=$_freedas_node_14~
    &'15'=$_freedas_node_15~
    &'16'=$_freedas_node_16~
    &'17'=$_freedas_node_17~
    &'18'=$_freedas_node_18~
    &'19'=$_freedas_node_19~
    &'20'=$_freedas_node_20~
    &'21'=$_freedas_node_21~
    &'22'=$_freedas_node_22~
    &'23'=$_freedas_node_23~
    &'24'=$_freedas_node_24~
    &'25'=$_freedas_node_25~
    &'26'=$_freedas_node_26~
    &'27'=$_freedas_node_27~
    &'28'=$_freedas_node_28~
    &'29'=$_freedas_node_29~
    &'30'=$_freedas_node_30~
    &'31'=$_freedas_node_31~
    &'32'=$_freedas_node_32~
    &'33'=$_freedas_node_33~
    &'34'=$_freedas_node_34~
    &'35'=$_freedas_node_35~
    &'36'=$_freedas_node_36~
    &'37'=$_freedas_node_37~
    &'38'=$_freedas_node_38~
    &'39'=$_freedas_node_39~
    &'40'=$_freedas_node_40~
    &'41'=$_freedas_node_41~
    &'42'=$_freedas_node_42~
    &'43'=$_freedas_node_43~
    &'44'=$_freedas_node_44~
    &'45'=$_freedas_node_45~
    &'46'=$_freedas_node_46~
    &'47'=$_freedas_node_47~
    &'48'=$_freedas_node_48~
    &'49'=$_freedas_node_49~
    &'50'=$_freedas_node_50~
    &'51'=$_freedas_node_51~
    &'52'=$_freedas_node_52~
    &'53'=$_freedas_node_53~
    &'54'=$_freedas_node_54~
    &'55'=$_freedas_node_55~
    &'56'=$_freedas_node_56~
    &'57'=$_freedas_node_57~
    &'58'=$_freedas_node_58~
    &'59'=$_freedas_node_59~
    &'60'=$_freedas_node_60~
    &'61'=$_freedas_node_61~
    &'62'=$_freedas_node_62~
    &'63'=$_freedas_node_63~
    &'64'=$_freedas_node_64~
    &'65'=$_freedas_node_65~
    &'66'=$_freedas_node_66~
    &'67'=$_freedas_node_67~
    &'68'=$_freedas_node_68~
    &'69'=$_freedas_node_69~
    &'70'=$_freedas_node_70~
    &'71'=$_freedas_node_71~
    &'72'=$_freedas_node_72~
    &'73'=$_freedas_node_73~
    &'74'=$_freedas_node_74~
    &'75'=$_freedas_node_75~
    &'76'=$_freedas_node_76~
    &'77'=$_freedas_node_77~
    &'78'=$_freedas_node_78~
    &'79'=$_freedas_node_79~
    &'80'=$_freedas_node_80~
    &'81'=$_freedas_node_81~
    &'82'=$_freedas_node_82~
    &'83'=$_freedas_node_83~
    &'84'=$_freedas_node_84~
    &'85'=$_freedas_node_85~
    &'86'=$_freedas_node_86~
    &'87'=$_freedas_node_87~
    &'88'=$_freedas_node_88~
    &'89'=$_freedas_node_89~
    &'90'=$_freedas_node_90~
    &'91'=$_freedas_node_91~
    &'92'=$_freedas_node_92~
    &'93'=$_freedas_node_93~
    &'94'=$_freedas_node_94~
    &'95'=$_freedas_node_95~
    &'96'=$_freedas_node_96~
    &'97'=$_freedas_node_97~
    &'98'=$_freedas_node_98~
    &'99'=$_freedas_node_99~
    &'100'=$_freedas_node_100~
    &'101'=$_freedas_node_101~
    &'102'=$_freedas_node_102~
    &'103'=$_freedas_node_103~
    &'104'=$_freedas_node_104~
    &'105'=$_freedas_node_105~
    &'106'=$_freedas_node_106~
    &'107'=$_freedas_node_107~
    &'108'=$_freedas_node_108~
    &'109'=$_freedas_node_109~
    &'110'=$_freedas_node_110~
    &'111'=$_freedas_node_111~
    &'112'=$_freedas_node_112~
    &'113'=$_freedas_node_113~
    &'114'=$_freedas_node_114~
    &'115'=$_freedas_node_115~
    &'116'=$_freedas_node_116~
    &'117'=$_freedas_node_117~
    &'118'=$_freedas_node_118~
    &'119'=$_freedas_node_119~
    &'120'=$_freedas_node_120~
    &'121'=$_freedas_node_121~
    &'122'=$_freedas_node_122~
    &'123'=$_freedas_node_123~
    &'124'=$_freedas_node_124~
    &'125'=$_freedas_node_125~
    &'126'=$_freedas_node_126~
    &'127'=$_freedas_node_127~
    &'128'=$_freedas_node_128~
    &'129'=$_freedas_node_129~
    &'130'=$_freedas_node_130~
    &'131'=$_freedas_node_131~
    &'132'=$_freedas_node_132~
    &'133'=$_freedas_node_133~
    &'134'=$_freedas_node_134~
    &'135'=$_freedas_node_135~
    &'136'=$_freedas_node_136~
    &'137'=$_freedas_node_137~
    &'138'=$_freedas_node_138~
    &'139'=$_freedas_node_139~
    &'140'=$_freedas_node_140~
    &'141'=$_freedas_node_141~
    &'142'=$_freedas_node_142~
    &'143'=$_freedas_node_143~
    &'144'=$_freedas_node_144~
    &'145'=$_freedas_node_145~
    &'146'=$_freedas_node_146~
    &'147'=$_freedas_node_147~
    &'148'=$_freedas_node_148~
    &'149'=$_freedas_node_149~
    &'150'=$_freedas_node_150~
    &'151'=$_freedas_node_151~
    &'152'=$_freedas_node_152~
    &'153'=$_freedas_node_153~
    &'154'=$_freedas_node_154~
    &'155'=$_freedas_node_155~
    &'156'=$_freedas_node_156~
    &'157'=$_freedas_node_157~
    &'158'=$_freedas_node_158~
    &'159'=$_freedas_node_159~
    &'160'=$_freedas_node_160~
    &'161'=$_freedas_node_161~
    &'162'=$_freedas_node_162~
    &'163'=$_freedas_node_163~
    &'164'=$_freedas_node_164~
    &'165'=$_freedas_node_165~
    &'166'=$_freedas_node_166~
    &'167'=$_freedas_node_167~
    &'168'=$_freedas_node_168~
    &'169'=$_freedas_node_169~
    &'170'=$_freedas_node_170~
    &'171'=$_freedas_node_171~
    &'172'=$_freedas_node_172~
    &'173'=$_freedas_node_173~
    &'174'=$_freedas_node_174~
    &'175'=$_freedas_node_175~
    &'176'=$_freedas_node_176~
    &'177'=$_freedas_node_177~
    &'178'=$_freedas_node_178~
    &'179'=$_freedas_node_179~
    &'180'=$_freedas_node_180~
    &'181'=$_freedas_node_181~
    &'182'=$_freedas_node_182~
    &'183'=$_freedas_node_183~
    &'184'=$_freedas_node_184~
    &'185'=$_freedas_node_185~
    &'186'=$_freedas_node_186~
    &'187'=$_freedas_node_187~
    &'188'=$_freedas_node_188~
    &'189'=$_freedas_node_189~
    &'190'=$_freedas_node_190~
    &'191'=$_freedas_node_191~
    &'192'=$_freedas_node_192~
    &'193'=$_freedas_node_193~
    &'194'=$_freedas_node_194~
    &'195'=$_freedas_node_195~
    &'196'=$_freedas_node_196~
    &'197'=$_freedas_node_197~
    &'198'=$_freedas_node_198~
    &'199'=$_freedas_node_199~
    &'200'=$_freedas_node_200~
    &'201'=$_freedas_node_201~
    &'202'=$_freedas_node_202~
    &'203'=$_freedas_node_203~
    &'204'=$_freedas_node_204~
    &'205'=$_freedas_node_205~
    &'206'=$_freedas_node_206~
    &'207'=$_freedas_node_207~
    &'208'=$_freedas_node_208~
    &'209'=$_freedas_node_209~
    &'210'=$_freedas_node_210~
    &'211'=$_freedas_node_211~
    &'212'=$_freedas_node_212~
    &'213'=$_freedas_node_213~
    &'214'=$_freedas_node_214~
    &'215'=$_freedas_node_215~
    &'216'=$_freedas_node_216~
    &'217'=$_freedas_node_217~
    &'218'=$_freedas_node_218~
    &'219'=$_freedas_node_219~
    &'220'=$_freedas_node_220~
    &'221'=$_freedas_node_221~
    &'222'=$_freedas_node_222~
    &'223'=$_freedas_node_223~
    &'224'=$_freedas_node_224~
    &'225'=$_freedas_node_225~
    &'226'=$_freedas_node_226~
    &'227'=$_freedas_node_227~
    &'228'=$_freedas_node_228~
    &'229'=$_freedas_node_229~
    &'230'=$_freedas_node_230~
    &'231'=$_freedas_node_231~
    &'232'=$_freedas_node_232~
    &'233'=$_freedas_node_233~
    &'234'=$_freedas_node_234~
    &'235'=$_freedas_node_235~
    &'236'=$_freedas_node_236~
    &'237'=$_freedas_node_237~
    &'238'=$_freedas_node_238~
    &'239'=$_freedas_node_239~
    &'240'=$_freedas_node_240~
    &'241'=$_freedas_node_241~
    &'242'=$_freedas_node_242~
    &'243'=$_freedas_node_243~
    &'244'=$_freedas_node_244~
    &'245'=$_freedas_node_245~
    &'246'=$_freedas_node_246~
    &'247'=$_freedas_node_247~
    &'248'=$_freedas_node_248~
    &'249'=$_freedas_node_249~
    &'250'=$_freedas_node_250~
    &'251'=$_freedas_node_251~
    &'252'=$_freedas_node_252~
    &'253'=$_freedas_node_253~
    &'254'=$_freedas_node_254~
    &'255'=$_freedas_node_255~
]

var _freedas_completer = {|@words|
    if (< (count $words) 2) {
        return
    }
    var cur = $words[-1]
    var limit = (- (count $words) 1)
    var node = '0'
    var after_dd = $false
    var prev_flag = ''
    var i = 1

    while (< $i $limit) {
        var w = $words[$i]
        if (eq $w '--') {
            set after_dd = $true
            break
        }
        if (and (str:has-prefix $w '--') (str:contains $w '=')) {
            set i = (+ $i 1)
            continue
        }
        var fkey = $node':'$w
        if (and (has-key $_freedas_val_flags $fkey) $_freedas_val_flags[$fkey]) {
            if (< (+ $i 1) $limit) {
                set i = (+ $i 2)
                continue
            } else {
                set prev_flag = $w
                break
            }
        }
        if (str:has-prefix $w '-') {
            set i = (+ $i 1)
            continue
        }
        var skey = $node':'$w
        if (has-key $_freedas_sub_next $skey) {
            set node = $_freedas_sub_next[$skey]
        }
        set i = (+ $i 1)
    }

    if $after_dd {
        edit:complete-filename $cur
        return
    }
    var eq_flag = ''
    var eq_val = ''
    if (and (eq $prev_flag '') (str:has-prefix $cur '--') (str:contains $cur '=')) {
        var parts = [(str:split &max=2 '=' $cur)]
        set eq_flag = $parts[0]
        set eq_val = $parts[1]
    }
    $_freedas_dispatch[$node] $cur $prev_flag $eq_flag $eq_val
}

set edit:completion:arg-completer[freedas] = $_freedas_completer
