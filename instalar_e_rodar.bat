@echo off
setlocal
cd /d "%~dp0"
 title Trofeo LCD - Compilar e executar
 echo ============================================================
 echo TROFEO LCD 2.30 - DISCORD VOICE - COMPILAR E EXECUTAR
 echo ============================================================
 if not exist "instalar_e_rodar.ps1" (
   echo ERRO: instalar_e_rodar.ps1 nao encontrado.
   > erro.txt echo Arquivo instalar_e_rodar.ps1 nao encontrado na pasta do projeto.
   pause
   exit /b 1
 )
 powershell.exe -NoLogo -NoProfile -ExecutionPolicy Bypass -File "%~dp0instalar_e_rodar.ps1"

 set "RC=%ERRORLEVEL%"
 if not "%RC%"=="0" (
   echo.
   echo A compilacao ou inicializacao falhou. Consulte erro.txt e compilacao.log.
   if not exist erro.txt echo Codigo de saida: %RC%>erro.txt
   pause
   exit /b %RC%
 )
 echo.
 echo Trofeo LCD iniciado com sucesso.
 timeout /t 3 >nul
 exit /b 0
