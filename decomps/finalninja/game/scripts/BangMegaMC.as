package
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1392")]
   public dynamic class BangMegaMC extends MovieClip
   {
      
      public function BangMegaMC()
      {
         super();
         addFrameScript(0,this.frame1,23,this.frame24);
      }
      
      internal function frame1() : *
      {
         NitromeGame.sound_manager.playSound("bang4");
      }
      
      internal function frame24() : *
      {
         parent.removeChild(this);
         stop();
      }
   }
}

