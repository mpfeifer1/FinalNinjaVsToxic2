package com.nitrome.game
{
   import flash.events.MouseEvent;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1919")]
   public class MusicToggle extends SimpleButton
   {
      
      public function MusicToggle()
      {
         super();
         addFrameScript(0,this.frame1,9,this.frame10,19,this.frame20,29,this.frame30);
         if(!NitromeGame.music)
         {
            gotoAndStop("_off_up");
         }
         else
         {
            gotoAndStop("_on_up");
         }
         addEventListener(MouseEvent.CLICK,this.onClick);
      }
      
      internal function frame1() : *
      {
         stop();
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         super.onClick(param1);
         NitromeGame.sound_manager.toggleMusic();
         this.updateGraphic();
      }
      
      internal function frame30() : *
      {
         stop();
      }
      
      internal function frame20() : *
      {
         stop();
      }
      
      internal function frame10() : *
      {
         stop();
      }
      
      override protected function updateGraphic() : void
      {
         if(over)
         {
            if(NitromeGame.sound_manager.music)
            {
               gotoAndStop("_on_over");
            }
            else if(!NitromeGame.sound_manager.music)
            {
               gotoAndStop("_off_over");
            }
         }
         else if(NitromeGame.sound_manager.music)
         {
            gotoAndStop("_on_up");
         }
         else if(!NitromeGame.sound_manager.music)
         {
            gotoAndStop("_off_up");
         }
      }
   }
}

