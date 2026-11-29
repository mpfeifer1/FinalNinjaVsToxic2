package
{
   import flash.display.MovieClip;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1572")]
   public dynamic class ForceFieldMC1 extends MovieClip
   {
      
      public var field:MovieClip;
      
      public function ForceFieldMC1()
      {
         super();
         addFrameScript(0,this.frame1,19,this.frame20);
      }
      
      internal function frame1() : *
      {
         stop();
      }
      
      internal function frame20() : *
      {
         stop();
      }
   }
}

