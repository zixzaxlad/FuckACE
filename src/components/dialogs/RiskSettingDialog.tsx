import {
  Alert,
  Button,
  Dialog,
  DialogActions,
  DialogContent,
  DialogTitle,
  Typography,
} from '@mui/material';

interface RiskSettingDialogProps {
  open: boolean;
  settingLabel: string;
  onCancel: () => void;
  onConfirm: () => void;
}

export function RiskSettingDialog({ open, settingLabel, onCancel, onConfirm }: RiskSettingDialogProps) {
  return (
    <Dialog open={open} onClose={onCancel} maxWidth="xs" fullWidth>
      <DialogTitle>确认开启高风险项</DialogTitle>
      <DialogContent dividers>
        <Typography variant="body2" sx={{ mb: 1.5, fontSize: '0.84rem' }}>
          即将开启：{settingLabel}
        </Typography>
        <Alert severity="warning" variant="outlined" sx={{ mb: 1.5 }}>
          I/O 优先级与内存优先级这两项的风险相对前三项更大，不建议开启
        </Alert>
        <Typography variant="caption" color="text.secondary" component="p" sx={{ m: 0 }}>
          这两项对 ACE 进程调度关系的改动幅度更大，可能导致问题，一般来说默认开启的前两项就足够了。
        </Typography>
      </DialogContent>
      <DialogActions>
        <Button size="small" variant="outlined" onClick={onCancel}>
          保持关闭
        </Button>
        <Button size="small" onClick={onConfirm} color="warning" variant="contained">
          仍然开启
        </Button>
      </DialogActions>
    </Dialog>
  );
}
